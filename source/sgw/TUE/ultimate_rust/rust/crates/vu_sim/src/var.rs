// SPDX-License-Identifier: MPL-2.0

use indexmap::IndexMap;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use vu_gd::{Vec2, Vec3};

pub type PId = usize;

pub type Shared<T> = Rc<RefCell<T>>;
pub fn shared<T>(t: T) -> Shared<T> {
    Rc::new(RefCell::new(t))
}

#[derive(Clone, Default)]
pub enum Var {
    #[default]
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    V2(Vec2),
    V3(Vec3),
    Arr(Arr),
    Dict(Dict),
    P(PId),
    Rel(Shared<crate::release::Release>),
    Disc(Shared<crate::disc_flight::State>),
    Inner(Shared<crate::inner::Inner>),
    PV3(Rc<Vec<Vec3>>),
}

#[derive(Clone, Default)]
pub struct Arr(pub Rc<RefCell<Vec<Var>>>);

#[derive(Clone, Default)]
pub struct Dict(pub Rc<RefCell<IndexMap<Key, Var>>>);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    S(Rc<str>),
    I(i64),
    P(PId),
    B(bool),
    F(u64),
}

impl From<&str> for Key {
    fn from(s: &str) -> Key {
        Key::S(s.into())
    }
}
impl From<String> for Key {
    fn from(s: String) -> Key {
        Key::S(s.into())
    }
}
impl From<i64> for Key {
    fn from(i: i64) -> Key {
        Key::I(i)
    }
}

impl Var {
    pub fn truthy(&self) -> bool {
        match self {
            Var::Nil => false,
            Var::Bool(b) => *b,
            Var::Int(i) => *i != 0,
            Var::Float(f) => *f != 0.0,
            Var::Str(s) => !s.is_empty(),
            Var::V2(v) => *v != Vec2::ZERO,
            Var::V3(v) => *v != Vec3::ZERO,
            Var::Arr(a) => !a.0.borrow().is_empty(),
            Var::Dict(d) => !d.0.borrow().is_empty(),
            Var::PV3(a) => !a.is_empty(),
            Var::P(_) | Var::Rel(_) | Var::Disc(_) | Var::Inner(_) => true,
        }
    }
    pub fn is_nil(&self) -> bool {
        matches!(self, Var::Nil)
    }
    pub fn f(&self) -> f64 {
        match self {
            Var::Float(f) => *f,
            Var::Int(i) => *i as f64,
            Var::Bool(b) => *b as i64 as f64,
            other => panic!("float() of {other:?}"),
        }
    }
    pub fn i(&self) -> i64 {
        match self {
            Var::Int(i) => *i,
            Var::Float(f) => *f as i64,
            Var::Bool(b) => *b as i64,
            other => panic!("int() of {other:?}"),
        }
    }
    pub fn b(&self) -> bool {
        match self {
            Var::Bool(b) => *b,
            other => other.truthy(),
        }
    }
    pub fn s(&self) -> Rc<str> {
        match self {
            Var::Str(s) => s.clone(),
            other => panic!("String of {other:?}"),
        }
    }
    pub fn v3(&self) -> Vec3 {
        match self {
            Var::V3(v) => *v,
            other => panic!("Vector3 of {other:?}"),
        }
    }
    pub fn v2(&self) -> Vec2 {
        match self {
            Var::V2(v) => *v,
            other => panic!("Vector2 of {other:?}"),
        }
    }
    pub fn arr(&self) -> Arr {
        match self {
            Var::Arr(a) => a.clone(),
            other => panic!("Array of {other:?}"),
        }
    }
    pub fn dict(&self) -> Dict {
        match self {
            Var::Dict(d) => d.clone(),
            other => panic!("Dictionary of {other:?}"),
        }
    }
    pub fn p(&self) -> Option<PId> {
        match self {
            Var::P(p) => Some(*p),
            Var::Nil => None,
            other => panic!("PlayerState of {other:?}"),
        }
    }
    pub fn inner(&self) -> Option<Shared<crate::inner::Inner>> {
        match self {
            Var::Inner(r) => Some(r.clone()),
            Var::Nil => None,
            other => panic!("Inner of {other:?}"),
        }
    }
    pub fn rel(&self) -> Option<Shared<crate::release::Release>> {
        match self {
            Var::Rel(r) => Some(r.clone()),
            Var::Nil => None,
            other => panic!("Release of {other:?}"),
        }
    }
    pub fn eq_gd(&self, o: &Var) -> bool {
        match (self, o) {
            (Var::Nil, Var::Nil) => true,
            (Var::Bool(a), Var::Bool(b)) => a == b,
            (Var::Int(a), Var::Int(b)) => a == b,
            (Var::Float(a), Var::Float(b)) => a == b,
            (Var::Int(a), Var::Float(b)) | (Var::Float(b), Var::Int(a)) => (*a as f64) == *b,
            (Var::Str(a), Var::Str(b)) => a == b,
            (Var::V2(a), Var::V2(b)) => a == b,
            (Var::V3(a), Var::V3(b)) => a == b,
            (Var::P(a), Var::P(b)) => a == b,
            (Var::Rel(a), Var::Rel(b)) => Rc::ptr_eq(a, b),
            (Var::Disc(a), Var::Disc(b)) => Rc::ptr_eq(a, b),
            (Var::Inner(a), Var::Inner(b)) => Rc::ptr_eq(a, b),
            (Var::Arr(a), Var::Arr(b)) => {
                let (a, b) = (a.0.borrow(), b.0.borrow());
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.eq_gd(y))
            }
            (Var::Dict(a), Var::Dict(b)) => {
                let (a, b) = (a.0.borrow(), b.0.borrow());
                a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| v.eq_gd(w)))
            }
            (Var::PV3(a), Var::PV3(b)) => a == b,
            _ => false,
        }
    }
    pub fn as_key(&self) -> Key {
        match self {
            Var::Str(s) => Key::S(s.clone()),
            Var::Int(i) => Key::I(*i),
            Var::P(p) => Key::P(*p),
            Var::Bool(b) => Key::B(*b),
            Var::Float(f) => Key::F(f.to_bits()),
            other => panic!("dictionary key {other:?}"),
        }
    }
}

impl fmt::Debug for Var {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Var::Nil => write!(f, "null"),
            Var::Bool(b) => write!(f, "{b}"),
            Var::Int(i) => write!(f, "{i}"),
            Var::Float(x) => write!(f, "{x:?}"),
            Var::Str(s) => write!(f, "{s:?}"),
            Var::V2(v) => write!(f, "{v:?}"),
            Var::V3(v) => write!(f, "{v:?}"),
            Var::Arr(a) => write!(f, "{:?}", a.0.borrow()),
            Var::Dict(d) => write!(f, "{:?}", d.0.borrow()),
            Var::P(p) => write!(f, "<player {p}>"),
            Var::Rel(_) => write!(f, "<Release>"),
            Var::Disc(_) => write!(f, "<DiscState>"),
            Var::Inner(_) => write!(f, "<Inner>"),
            Var::PV3(a) => write!(f, "PV3{:?}", a),
        }
    }
}

macro_rules! from_var {
    ($t:ty, $v:ident, $e:expr) => {
        impl From<$t> for Var {
            fn from($v: $t) -> Var {
                $e
            }
        }
    };
}
from_var!(bool, x, Var::Bool(x));
from_var!(i64, x, Var::Int(x));
from_var!(i32, x, Var::Int(x as i64));
from_var!(f64, x, Var::Float(x));
from_var!(&str, x, Var::Str(x.into()));
from_var!(String, x, Var::Str(x.into()));
from_var!(Rc<str>, x, Var::Str(x));
from_var!(Vec3, x, Var::V3(x));
from_var!(Vec2, x, Var::V2(x));
from_var!(Arr, x, Var::Arr(x));
from_var!(Dict, x, Var::Dict(x));
from_var!(Shared<crate::release::Release>, x, Var::Rel(x));
from_var!(Shared<crate::disc_flight::State>, x, Var::Disc(x));
from_var!(Shared<crate::inner::Inner>, x, Var::Inner(x));
impl From<Option<PId>> for Var {
    fn from(p: Option<PId>) -> Var {
        match p {
            Some(p) => Var::P(p),
            None => Var::Nil,
        }
    }
}

impl Arr {
    pub fn new() -> Arr {
        Arr::default()
    }
    pub fn from_vec(v: Vec<Var>) -> Arr {
        Arr(Rc::new(RefCell::new(v)))
    }
    pub fn len(&self) -> usize {
        self.0.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }
    pub fn at(&self, i: i64) -> Var {
        let b = self.0.borrow();
        let n = b.len() as i64;
        let k = if i < 0 { i + n } else { i };
        b[k as usize].clone()
    }
    pub fn set(&self, i: i64, v: impl Into<Var>) {
        let mut b = self.0.borrow_mut();
        let n = b.len() as i64;
        let k = if i < 0 { i + n } else { i };
        b[k as usize] = v.into();
    }
    pub fn push(&self, v: impl Into<Var>) {
        self.0.borrow_mut().push(v.into());
    }
    pub fn pop_front(&self) -> Var {
        let mut b = self.0.borrow_mut();
        if b.is_empty() {
            Var::Nil
        } else {
            b.remove(0)
        }
    }
    pub fn pop_back(&self) -> Var {
        self.0.borrow_mut().pop().unwrap_or(Var::Nil)
    }
    pub fn push_front(&self, v: impl Into<Var>) {
        self.0.borrow_mut().insert(0, v.into());
    }
    pub fn remove_at(&self, i: usize) {
        self.0.borrow_mut().remove(i);
    }
    pub fn find(&self, v: &Var) -> i64 {
        self.0.borrow().iter().position(|x| x.eq_gd(v)).map_or(-1, |k| k as i64)
    }
    pub fn has(&self, v: &Var) -> bool {
        self.find(v) >= 0
    }
    pub fn erase(&self, v: &Var) {
        let k = self.find(v);
        if k >= 0 {
            self.0.borrow_mut().remove(k as usize);
        }
    }
    pub fn duplicate(&self, deep: bool) -> Arr {
        let b = self.0.borrow();
        Arr::from_vec(if deep { b.iter().map(deep_copy).collect() } else { b.clone() })
    }
    pub fn slice(&self, begin: i64, end: i64) -> Arr {
        let b = self.0.borrow();
        let n = b.len() as i64;
        let fix = |x: i64| if x < 0 { (x + n).clamp(0, n) } else { x.clamp(0, n) };
        let (s, e) = (fix(begin), fix(end));
        Arr::from_vec(if s < e { b[s as usize..e as usize].to_vec() } else { vec![] })
    }
    pub fn items(&self) -> Vec<Var> {
        self.0.borrow().clone()
    }
    pub fn sort_custom(&self, less: impl FnMut(&Var, &Var) -> bool) {
        vu_gd::sort::sort_custom(&mut self.0.borrow_mut(), less);
    }
}

fn deep_copy(v: &Var) -> Var {
    match v {
        Var::Arr(a) => Var::Arr(a.duplicate(true)),
        Var::Dict(d) => Var::Dict(d.duplicate(true)),
        other => other.clone(),
    }
}

impl Dict {
    pub fn new() -> Dict {
        Dict::default()
    }
    pub fn len(&self) -> usize {
        self.0.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }
    pub fn get(&self, k: impl Into<Key>, default: impl Into<Var>) -> Var {
        self.0.borrow().get(&k.into()).cloned().unwrap_or_else(|| default.into())
    }
    pub fn at(&self, k: impl Into<Key>) -> Var {
        let k = k.into();
        self.0.borrow().get(&k).cloned().unwrap_or_else(|| panic!("dictionary has no key {k:?}"))
    }
    pub fn set(&self, k: impl Into<Key>, v: impl Into<Var>) {
        self.0.borrow_mut().insert(k.into(), v.into());
    }
    pub fn has(&self, k: impl Into<Key>) -> bool {
        self.0.borrow().contains_key(&k.into())
    }
    pub fn erase(&self, k: impl Into<Key>) -> bool {
        self.0.borrow_mut().shift_remove(&k.into()).is_some()
    }
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }
    pub fn keys(&self) -> Vec<Key> {
        self.0.borrow().keys().cloned().collect()
    }
    pub fn values(&self) -> Vec<Var> {
        self.0.borrow().values().cloned().collect()
    }
    pub fn items(&self) -> Vec<(Key, Var)> {
        self.0.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    pub fn duplicate(&self, deep: bool) -> Dict {
        let b = self.0.borrow();
        let m: IndexMap<Key, Var> =
            b.iter().map(|(k, v)| (k.clone(), if deep { deep_copy(v) } else { v.clone() })).collect();
        Dict(Rc::new(RefCell::new(m)))
    }
    pub fn merge(&self, o: &Dict, overwrite: bool) {
        let items = o.items();
        let mut b = self.0.borrow_mut();
        for (k, v) in items {
            if overwrite || !b.contains_key(&k) {
                b.insert(k, v);
            }
        }
    }
}

#[macro_export]
macro_rules! dict {
    () => { $crate::var::Dict::new() };
    ($($k:expr => $v:expr),+ $(,)?) => {{
        let d = $crate::var::Dict::new();
        $( d.set($k, $v); )+
        d
    }};
}

#[macro_export]
macro_rules! arr {
    () => { $crate::var::Arr::new() };
    ($($v:expr),+ $(,)?) => {{
        $crate::var::Arr::from_vec(vec![$( $crate::var::Var::from($v) ),+])
    }};
}

impl fmt::Debug for Arr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0.borrow())
    }
}
impl fmt::Debug for Dict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0.borrow())
    }
}
