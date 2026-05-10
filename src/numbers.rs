use std::marker::PhantomData;

use crate::bool::{Bool, False, True};

#[derive(Default)]
pub struct Zero;

pub struct Succ<T: NonNegative> {
    _data: PhantomData<T>,
}

pub trait NonNegative: Number {}
impl NonNegative for Zero {}
impl<T: NonNegative> NonNegative for Succ<T> {}

impl<T: NonNegative> Default for Succ<T> {
    fn default() -> Self {
        Self { _data: PhantomData }
    }
}

pub type One = Succ<Zero>;
pub type Two = Succ<One>;
pub type Three = Succ<Two>;

pub struct Pred<T: NonPositive> {
    _data: PhantomData<T>,
}
pub trait NonPositive: Number {}
impl NonPositive for Zero {}
impl<T: NonPositive> NonPositive for Pred<T> {}

impl<T: NonPositive> Default for Pred<T> {
    fn default() -> Self {
        Self { _data: PhantomData }
    }
}

pub type NegOne = Pred<Zero>;
pub type NegTwo = Pred<NegOne>;
pub type NegThree = Pred<NegTwo>;

pub trait NonZero: Number {}
impl<T: NonNegative> NonZero for Succ<T> {}
impl<T: NonPositive> NonZero for Pred<T> {}

pub trait Add<T>: Number {
    type Result: Number;
}
pub type Plus<A, B> = <A as Add<B>>::Result;

impl<U: Number> Add<U> for Zero {
    type Result = U;
}

impl<A: NonNegative, B: NonNegative> Add<B> for Succ<A>
where
    A: Add<B>,
    Plus<A, B>: NonNegative,
{
    type Result = Succ<Plus<A, B>>;
}

impl<A: NonPositive, B: NonPositive> Add<B> for Pred<A>
where
    A: Add<B>,
    Plus<A, B>: NonPositive,
{
    type Result = Pred<Plus<A, B>>;
}

impl<A: NonPositive, B: NonNegative> Add<Succ<B>> for Pred<A>
where
    A: Add<B>,
{
    type Result = Plus<A, B>;
}

impl<A: NonNegative, B: NonPositive> Add<Pred<B>> for Succ<A>
where
    A: Add<B>,
{
    type Result = Plus<A, B>;
}

pub trait Neg: Number {
    type Result: Number;
}
pub type Negate<T> = <T as Neg>::Result;

impl Neg for Zero {
    type Result = Zero;
}

impl<T: NonNegative + Neg> Neg for Succ<T>
where
    Negate<T>: NonPositive,
{
    type Result = Pred<Negate<T>>;
}

impl<T: NonPositive + Neg> Neg for Pred<T>
where
    Negate<T>: NonNegative,
{
    type Result = Succ<Negate<T>>;
}

pub type Minus<A, B> = Plus<A, Negate<B>>;

pub trait Number {
    type IsNegative: Bool;
}
impl Number for Zero {
    type IsNegative = False;
}
impl<T: NonNegative> Number for Succ<T> {
    type IsNegative = False;
}
impl<T: NonPositive> Number for Pred<T> {
    type IsNegative = True;
}

pub trait Calculable<T>: Add<T> + Neg + Add<Negate<T>> + Number
where
    T: Neg,
{
}
impl<A, B> Calculable<B> for A
where
    A: Add<B> + Neg + Add<Negate<B>> + Number,
    B: Neg,
{
}

pub type LessThan<A, B> = <Minus<A, B> as Number>::IsNegative;

#[cfg(test)]
mod test {
    use crate::test_utils::static_type_eq;

    use super::*;

    #[test]
    fn test_add_positive() {
        static_type_eq!(One, Plus<Zero, One>);
        static_type_eq!(One, Plus<One, Zero>);
        static_type_eq!(Two, Plus<One, One>);
    }

    #[test]
    fn test_add_negative() {
        static_type_eq!(NegOne, Plus<Zero, NegOne>);
        static_type_eq!(NegOne, Plus<NegOne, Zero>);
        static_type_eq!(NegTwo, Plus<NegOne, NegOne>);
    }

    #[test]
    fn test_add_negative_positive() {
        static_type_eq!(Zero, Plus<One, NegOne>);
        static_type_eq!(Zero, Plus<NegOne, One>);
        static_type_eq!(Zero, Plus<Two, NegTwo>);
        static_type_eq!(Zero, Plus<NegTwo, Two>);

        static_type_eq!(One, Plus<NegOne, Two>);
        static_type_eq!(One, Plus<Two, NegOne>);

        static_type_eq!(NegOne, Plus<One, NegTwo>);
        static_type_eq!(NegOne, Plus<NegTwo, One>);
    }

    #[test]
    fn test_add_negate() {
        static_type_eq!(Zero, Negate<Zero>);
        static_type_eq!(One, Negate<NegOne>);
        static_type_eq!(NegOne, Negate<One>);
        static_type_eq!(Two, Negate<NegTwo>);
        static_type_eq!(NegTwo, Negate<Two>);
    }

    #[test]
    fn test_minus() {
        static_type_eq!(NegOne, Minus<Zero, One>);
        static_type_eq!(One, Minus<One, Zero>);
        static_type_eq!(Zero, Minus<One, One>);
    }

    #[test]
    fn test_lt() {
        static_type_eq!(True, LessThan<Zero, One>);
        static_type_eq!(False, LessThan<One, Zero>);
        static_type_eq!(False, LessThan<Zero, Zero>);
    }
}
