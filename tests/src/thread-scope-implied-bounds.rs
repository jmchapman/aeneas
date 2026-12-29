//@ [!lean] skip
//@ [lean] known-failure
//@ [lean] aeneas-args=-model-thread-scope
// The token model must not discard the implied 'env: 'scope requirement
// of a higher-ranked bound in a user signature.
pub trait RefTrait<T> {
    fn get(&self) -> T;
}

pub fn requires_scope<'env, P>(_p: &'env P)
where
    P: for<'scope> RefTrait<std::thread::Scope<'scope, 'env>>,
{
}
