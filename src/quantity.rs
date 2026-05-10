use std::{fmt, marker::PhantomData, ops};

use crate::unit;

// TODO: create some struct for M that handle prefix like k and M. Maybe one that is like BigDecimal
// from java, aka something that can grow and shrink indefinitely without losing digits and the
// prefix is calculated dynamically. Then maybe a simpler struct that has a static prefix in the
// type.
pub type Meter<M> = Quantity<M, unit::Meter>;
pub type Second<M> = Quantity<M, unit::Second>;
pub type Scalar<M> = Quantity<M, unit::Scalar>;

pub struct Quantity<M, U: unit::Unit> {
    magnitude: M,
    _unit: PhantomData<U>,
}

// TODO: impl some into_inner and convenience functions like that
impl<M, U: unit::Unit> Quantity<M, U> {
    pub fn new(magnitude: M) -> Self {
        Self {
            magnitude,
            _unit: PhantomData,
        }
    }
}

impl<M, U: unit::Unit> PartialEq for Quantity<M, U>
where
    M: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.magnitude == other.magnitude
    }
}

impl<M, U: unit::Unit> Eq for Quantity<M, U> where M: Eq {}

// TODO: is it possible to make a more readable string of the unit?
impl<M, U: unit::Unit> fmt::Debug for Quantity<M, U>
where
    M: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Quantity")
            .field("magnitude", &self.magnitude)
            .field("_unit", &self._unit)
            .finish()
    }
}

impl<L, R, U: unit::Unit> ops::Add<Quantity<R, U>> for Quantity<L, U>
where
    L: ops::Add<R>,
{
    type Output = Quantity<L::Output, U>;

    fn add(self, rhs: Quantity<R, U>) -> Self::Output {
        Self::Output::new(self.magnitude + rhs.magnitude)
    }
}

impl<L, R, UL: unit::Unit, UR: unit::Unit> ops::Mul<Quantity<R, UR>> for Quantity<L, UL>
where
    L: ops::Mul<R>,
    UL: unit::Merge<UR>,
{
    type Output = Quantity<L::Output, unit::Multiply<UL, UR>>;

    fn mul(self, rhs: Quantity<R, UR>) -> Self::Output {
        Self::Output::new(self.magnitude * rhs.magnitude)
    }
}

// TODO: impl the rest of the math operators

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(Meter::new(5), Meter::new(2) + Meter::new(3));
    }

    #[test]
    fn test_multiplication() {
        assert_eq!(Meter::new(6), Scalar::new(2) * Meter::new(3));
    }
}
