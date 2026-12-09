use auto_impl::auto_impl;

#[auto_impl(Box, Rc, Arc)]
trait Trait {
    fn foo() -> Self;
}

fn main() {}
