//@ [!lean] skip
//@ [lean] aeneas-args=-model-thread-scope
//! Regression for the standard library's scoped lifetime token. The
//! environment is borrowed by the closure, not stored in Scope itself.
#![feature(register_tool)]
#![register_tool(verify)]

pub fn read_in_scope(value: &u32) -> u32 {
    std::thread::scope(move |_| *value)
}

pub fn spawn_each(values: &[u32]) {
    std::thread::scope(move |scope| {
        for value in values {
            scope.spawn(move || *value);
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn scoped_read() {
        let data = [3, 5, 7];
        super::spawn_each(&[]);
        super::spawn_each(&data);
        assert_eq!(super::read_in_scope(&data[1]), 5);
    }
}
