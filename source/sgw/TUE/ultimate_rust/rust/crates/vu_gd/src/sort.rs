// SPDX-License-Identifier: MPL-2.0

const INTROSORT_THRESHOLD: i64 = 16;

struct Sorter<'a, T, F: FnMut(&T, &T) -> bool> {
    a: &'a mut [T],
    less: F,
}

impl<T: Clone, F: FnMut(&T, &T) -> bool> Sorter<'_, T, F> {
    #[inline]
    fn c(&mut self, i: i64, j: i64) -> bool {
        (self.less)(&self.a[i as usize], &self.a[j as usize])
    }
    #[inline]
    fn cv(&mut self, x: &T, j: i64) -> bool {
        (self.less)(x, &self.a[j as usize])
    }
    #[inline]
    fn vc(&mut self, i: i64, x: &T) -> bool {
        (self.less)(&self.a[i as usize], x)
    }
    #[inline]
    fn get(&self, i: i64) -> T {
        self.a[i as usize].clone()
    }
    #[inline]
    fn set(&mut self, i: i64, v: T) {
        self.a[i as usize] = v;
    }

    fn median_of_3_index(&mut self, a: i64, b: i64, c: i64) -> i64 {
        if self.c(a, b) {
            if self.c(b, c) {
                b
            } else if self.c(a, c) {
                c
            } else {
                a
            }
        } else if self.c(a, c) {
            a
        } else if self.c(b, c) {
            c
        } else {
            b
        }
    }

    fn push_heap(&mut self, first: i64, mut hole: i64, top: i64, value: T) {
        let mut parent = (hole - 1) / 2;
        while hole > top && self.vc(first + parent, &value) {
            let v = self.get(first + parent);
            self.set(first + hole, v);
            hole = parent;
            parent = (hole - 1) / 2;
        }
        self.set(first + hole, value);
    }
    fn pop_heap_to(&mut self, first: i64, last: i64, result: i64, value: T) {
        let v = self.get(first);
        self.set(result, v);
        self.adjust_heap(first, 0, last - first, value);
    }
    fn pop_heap(&mut self, first: i64, last: i64) {
        let v = self.get(last - 1);
        self.pop_heap_to(first, last - 1, last - 1, v);
    }
    fn adjust_heap(&mut self, first: i64, mut hole: i64, len: i64, value: T) {
        let top = hole;
        let mut second = 2 * hole + 2;
        while second < len {
            if self.c(first + second, first + (second - 1)) {
                second -= 1;
            }
            let v = self.get(first + second);
            self.set(first + hole, v);
            hole = second;
            second = 2 * (second + 1);
        }
        if second == len {
            let v = self.get(first + (second - 1));
            self.set(first + hole, v);
            hole = second - 1;
        }
        self.push_heap(first, hole, top, value);
    }
    fn sort_heap(&mut self, first: i64, mut last: i64) {
        while last - first > 1 {
            self.pop_heap(first, last);
            last -= 1;
        }
    }
    fn make_heap(&mut self, first: i64, last: i64) {
        if last - first < 2 {
            return;
        }
        let len = last - first;
        let mut parent = (len - 2) / 2;
        loop {
            let v = self.get(first + parent);
            self.adjust_heap(first, parent, len, v);
            if parent == 0 {
                return;
            }
            parent -= 1;
        }
    }
    fn partial_sort(&mut self, first: i64, last: i64, middle: i64) {
        self.make_heap(first, middle);
        for i in middle..last {
            if self.c(i, first) {
                let v = self.get(i);
                self.pop_heap_to(first, middle, i, v);
            }
        }
        self.sort_heap(first, middle);
    }
    fn partitioner(&mut self, mut first: i64, mut last: i64, pivot: i64) -> i64 {
        let mut piv = pivot;
        loop {
            while first != pivot && self.c(first, piv) {
                first += 1;
            }
            last -= 1;
            while last != pivot && self.c(piv, last) {
                last -= 1;
            }
            if first >= last {
                return first;
            }
            if piv == first {
                piv = last;
            } else if piv == last {
                piv = first;
            }
            self.a.swap(first as usize, last as usize);
            first += 1;
        }
    }
    fn introsort(&mut self, first: i64, mut last: i64, mut depth: i64) {
        while last - first > INTROSORT_THRESHOLD {
            if depth == 0 {
                self.partial_sort(first, last, last);
                return;
            }
            depth -= 1;
            let m = self.median_of_3_index(first, first + (last - first) / 2, last - 1);
            let cut = self.partitioner(first, last, m);
            self.introsort(cut, last, depth);
            last = cut;
        }
    }
    fn unguarded_linear_insert(&mut self, mut last: i64, value: T) {
        let mut next = last - 1;
        while self.cv(&value, next) {
            let v = self.get(next);
            self.set(last, v);
            last = next;
            next -= 1;
        }
        self.set(last, value);
    }
    fn linear_insert(&mut self, first: i64, last: i64) {
        let val = self.get(last);
        if self.cv(&val, first) {
            let mut i = last;
            while i > first {
                let v = self.get(i - 1);
                self.set(i, v);
                i -= 1;
            }
            self.set(first, val);
        } else {
            self.unguarded_linear_insert(last, val);
        }
    }
    fn insertion_sort(&mut self, first: i64, last: i64) {
        if first == last {
            return;
        }
        let mut i = first + 1;
        while i != last {
            self.linear_insert(first, i);
            i += 1;
        }
    }
    fn unguarded_insertion_sort(&mut self, first: i64, last: i64) {
        for i in first..last {
            let v = self.get(i);
            self.unguarded_linear_insert(i, v);
        }
    }
    fn final_insertion_sort(&mut self, first: i64, last: i64) {
        if last - first > INTROSORT_THRESHOLD {
            self.insertion_sort(first, first + INTROSORT_THRESHOLD);
            self.unguarded_insertion_sort(first + INTROSORT_THRESHOLD, last);
        } else {
            self.insertion_sort(first, last);
        }
    }
}

fn bitlog(mut n: i64) -> i64 {
    let mut k = 0;
    while n != 1 {
        n >>= 1;
        k += 1;
    }
    k
}

pub fn sort_custom<T: Clone>(a: &mut [T], less: impl FnMut(&T, &T) -> bool) {
    let n = a.len() as i64;
    if n == 0 {
        return;
    }
    let mut s = Sorter { a, less };
    s.introsort(0, n, bitlog(n) * 2);
    s.final_insertion_sort(0, n);
}

pub fn sort_f64(a: &mut [f64]) {
    sort_custom(a, |x, y| x < y)
}
