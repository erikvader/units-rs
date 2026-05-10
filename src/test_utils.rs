// NOTE: to silence unused pub(crate) use ...
#![allow(unused_imports)]

macro_rules! static_type_eq {
    ($t1:ty, $t2:ty) => {
        let _: Option<$t1> = None::<$t2>;
    };
}
pub(crate) use static_type_eq;

macro_rules! dynamic_type_eq {
    ($t1:ty, $t2:ty) => {
        assert_eq!(
            std::any::TypeId::of::<$t1>(),
            std::any::TypeId::of::<$t2>(),
            "testing if types {} and {} are the same",
            std::any::type_name::<$t1>(),
            std::any::type_name::<$t2>(),
        );
    };
}
pub(crate) use dynamic_type_eq;

macro_rules! dynamic_type_ne {
    ($t1:ty, $t2:ty) => {
        assert_ne!(
            std::any::TypeId::of::<$t1>(),
            std::any::TypeId::of::<$t2>(),
            "testing if types {} and {} are different",
            std::any::type_name::<$t1>(),
            std::any::type_name::<$t2>(),
        );
    };
}
pub(crate) use dynamic_type_ne;

#[cfg(test)]
mod test {
    #[test]
    fn test_static() {
        static_type_eq!(u8, u8);
    }

    #[test]
    fn test_dyn_eq() {
        dynamic_type_eq!(u8, u8);
        dynamic_type_ne!(u16, u8);
    }
}
