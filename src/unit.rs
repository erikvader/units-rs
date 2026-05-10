use std::marker::PhantomData;

use crate::{
    bool::{Bool, False, True},
    numbers as num, si,
};

// TODO: a cool macro to construct units from letters
pub type Meter = Cons<si::Meter, num::One, ()>;
pub type Second = Cons<si::Second, num::One, ()>;
pub type Scalar = ();

pub trait Unit {}

pub struct Cons<B: si::BaseUnit, E: num::Number, R: Unit> {
    _data: PhantomData<(B, E, R)>,
}

impl Unit for () {}
impl<B: si::BaseUnit, E: num::Number, R: Unit> Unit for Cons<B, E, R> {}

pub trait Merge<O: Unit> {
    type Result: Unit;
}
pub type Multiply<A, B> = <A as Merge<B>>::Result;

impl<B: si::BaseUnit, E: num::Number, R: Unit> Merge<()> for Cons<B, E, R> {
    type Result = Cons<B, E, R>;
}

impl<B: si::BaseUnit, E: num::Number, R: Unit> Merge<Cons<B, E, R>> for () {
    type Result = Cons<B, E, R>;
}

impl Merge<()> for () {
    type Result = ();
}

impl<B1: si::BaseUnit, E1: num::Number, R1: Unit, B2: si::BaseUnit, E2: num::Number, R2: Unit>
    Merge<Cons<B1, E1, R1>> for Cons<B2, E2, R2>
where
    Self: MergePriv<Cons<B1, E1, R1>, si::Before<B2, B1>, si::Equal<B2, B1>>,
    B2: si::Comp<B1>,
{
    type Result =
        <Self as MergePriv<Cons<B1, E1, R1>, si::Before<B2, B1>, si::Equal<B2, B1>>>::Result;
}

pub trait MergePriv<O: Unit, Be: Bool, Eq: Bool> {
    type Result: Unit;
}

impl<B1: si::BaseUnit, E1: num::Number, R1: Unit, B2: si::BaseUnit, E2: num::Number, R2: Unit>
    MergePriv<Cons<B1, E1, R1>, True, False> for Cons<B2, E2, R2>
where
    R2: Merge<Cons<B1, E1, R1>>,
{
    type Result = Cons<B2, E2, Multiply<R2, Cons<B1, E1, R1>>>;
}

impl<B1: si::BaseUnit, E1: num::Number, R1: Unit, B2: si::BaseUnit, E2: num::Number, R2: Unit>
    MergePriv<Cons<B1, E1, R1>, False, False> for Cons<B2, E2, R2>
where
    R1: Merge<Self>,
{
    type Result = Cons<B1, E1, Multiply<R1, Self>>;
}

impl<E1: num::Number, R1: Unit, B: si::BaseUnit, E2: num::Number, R2: Unit>
    MergePriv<Cons<B, E1, R1>, False, True> for Cons<B, E2, R2>
where
    E1: num::Add<E2>,
    R1: Merge<R2>,
    Cons<B, num::Plus<E1, E2>, Multiply<R1, R2>>: FilterCons,
{
    type Result = <Cons<B, num::Plus<E1, E2>, Multiply<R1, R2>> as FilterCons>::Result;
}

pub trait FilterCons {
    type Result: Unit;
}

impl<B: si::BaseUnit, R: Unit> FilterCons for Cons<B, num::Zero, R> {
    type Result = R;
}

impl<B: si::BaseUnit, E: num::NonNegative, R: Unit> FilterCons for Cons<B, num::Succ<E>, R> {
    type Result = Self;
}

impl<B: si::BaseUnit, E: num::NonPositive, R: Unit> FilterCons for Cons<B, num::Pred<E>, R> {
    type Result = Self;
}

pub trait Recip: Unit {
    type Result: Unit;
}
pub type Reciprocal<T> = <T as Recip>::Result;

impl Recip for () {
    type Result = ();
}

impl<B: si::BaseUnit, E: num::Neg, R: Recip> Recip for Cons<B, E, R> {
    type Result = Cons<B, num::Negate<E>, Reciprocal<R>>;
}

pub type Divide<A, B> = Multiply<A, Reciprocal<B>>;

#[cfg(test)]
mod test {
    use crate::test_utils::static_type_eq;

    use super::*;

    type SecondMeter = Cons<si::Meter, num::One, Cons<si::Second, num::One, ()>>;
    type SecondMeterRecip = Cons<si::Meter, num::NegOne, Cons<si::Second, num::NegOne, ()>>;
    type SquareMeter = Cons<si::Meter, num::Two, ()>;
    type InverseMeter = Cons<si::Meter, num::NegOne, ()>;

    #[test]
    fn test_multiply_base_cases() {
        static_type_eq!(Meter, Multiply<Scalar, Meter>);
        static_type_eq!(Meter, Multiply<Meter, Scalar>);
        static_type_eq!(Scalar, Multiply<Scalar, Scalar>);
    }

    #[test]
    fn test_multiply_different() {
        static_type_eq!(SecondMeter, Multiply<Meter, Second>);
        static_type_eq!(SecondMeter, Multiply<Second, Meter>);
    }

    #[test]
    fn test_multiply_the_same() {
        static_type_eq!(SquareMeter, Multiply<Meter, Meter>);
    }

    #[test]
    fn test_multiply_cancel() {
        static_type_eq!(Scalar, Multiply<Meter, InverseMeter>);
        static_type_eq!(Scalar, Multiply<InverseMeter, Meter>);
    }

    #[test]
    fn test_reciprocal() {
        static_type_eq!(SecondMeterRecip, Reciprocal<SecondMeter>);
    }

    #[test]
    fn test_division() {
        static_type_eq!(Scalar, Divide<Meter, Meter>);
        static_type_eq!(Meter, Divide<Meter, Scalar>);
        static_type_eq!(InverseMeter, Divide<Scalar, Meter>);
        static_type_eq!(Scalar, Divide<Scalar, Scalar>);
    }
}
