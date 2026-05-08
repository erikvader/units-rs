use crate::bool::{Bool, False, True};

pub trait BaseUnit {}

pub trait Comp<B> {
    type Before: Bool;
    type Equal: Bool;
}
pub type Before<A, B> = <A as Comp<B>>::Before;
pub type Equal<A, B> = <A as Comp<B>>::Equal;

macro_rules! define {
    (@create_struct $name:ident) => {
        pub struct $name;
        impl BaseUnit for $name {}
        impl Comp<$name> for $name {
            type Before = False;
            type Equal = True;
        }
    };
    (@comp_before $cur:ident) => {};
    (@comp_before $cur:ident $next:ident $($rest:tt)*) => {
        impl Comp<$next> for $cur {
            type Before = True;
            type Equal = False;
        }
        define!(@comp_before $cur $($rest)*);
    };
    (@comp_after $cur:ident) => {};
    (@comp_after $cur:ident $next:ident $($rest:tt)*) => {
        impl Comp<$next> for $cur {
            type Before = False;
            type Equal = False;
        }
        define!(@comp_after $cur $($rest)*);
    };
    (() ($($after:tt)*)) => {};
    (($cur:ident $($before:tt)*) ($($after:tt)*)) => {
        define!(@create_struct $cur);
        define!(@comp_before $cur $($before)*);
        define!(@comp_after $cur $($after)*);
        define!(($($before)*) ($cur $($after)*));
    };
}

define!((Kelvin Mole Candela Ampere Kilogram Meter Second) ());

#[cfg(test)]
mod test {
    use crate::test_utils::static_type_eq;

    use super::*;

    #[test]
    fn test_before() {
        static_type_eq!(True, Before<Kelvin, Second>);
        static_type_eq!(False, Before<Second, Kelvin>);
        static_type_eq!(False, Before<Kelvin, Kelvin>);
    }

    #[test]
    fn test_equal() {
        static_type_eq!(False, Equal<Kelvin, Second>);
        static_type_eq!(True, Equal<Kelvin, Kelvin>);
    }
}
