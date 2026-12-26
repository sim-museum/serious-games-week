// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::ops::Deref;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

pub struct OvCell<T: 'static> {
    init: fn() -> T,
    ptr: AtomicPtr<T>,
}

impl<T: 'static> OvCell<T> {
    pub const fn new(init: fn() -> T) -> Self {
        OvCell { init, ptr: AtomicPtr::new(ptr::null_mut()) }
    }

    fn cur(&self) -> &'static T {
        let p = self.ptr.load(Ordering::Acquire);
        if !p.is_null() {
            return unsafe { &*p };
        }
        let fresh = Box::into_raw(Box::new((self.init)()));
        match self.ptr.compare_exchange(ptr::null_mut(), fresh, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => unsafe { &*fresh },
            Err(old) => {
                drop(unsafe { Box::from_raw(fresh) });
                unsafe { &*old }
            }
        }
    }

    pub fn set(&self, v: T) {
        self.ptr.store(Box::into_raw(Box::new(v)), Ordering::Release);
    }

    pub fn get(&self) -> &'static T {
        self.cur()
    }
}

impl<T: 'static> Deref for OvCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.cur()
    }
}

#[derive(Clone, Debug)]
pub enum SwVal {
    B(bool),
    I(i64),
    F(f64),
    S(String),
    L(Vec<f64>),
}

impl SwVal {
    pub fn b(&self, n: &str) -> Result<bool, String> {
        match self {
            SwVal::B(x) => Ok(*x),
            SwVal::I(x) => Ok(*x != 0),
            SwVal::F(x) => Ok(*x != 0.0),
            _ => Err(format!("{n}: want bool, got {self:?}")),
        }
    }
    pub fn i(&self, n: &str) -> Result<i64, String> {
        match self {
            SwVal::I(x) => Ok(*x),
            SwVal::B(x) => Ok(*x as i64),
            _ => Err(format!("{n}: want int, got {self:?}")),
        }
    }
    pub fn f(&self, n: &str) -> Result<f64, String> {
        match self {
            SwVal::F(x) => Ok(*x),
            SwVal::I(x) => Ok(*x as f64),
            _ => Err(format!("{n}: want float, got {self:?}")),
        }
    }
    pub fn s(&self, n: &str) -> Result<String, String> {
        match self {
            SwVal::S(x) => Ok(x.clone()),
            _ => Err(format!("{n}: want str, got {self:?}")),
        }
    }
    pub fn l(&self, n: &str) -> Result<Vec<f64>, String> {
        match self {
            SwVal::L(x) => Ok(x.clone()),
            _ => Err(format!("{n}: want float list, got {self:?}")),
        }
    }
}
