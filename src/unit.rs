use std::marker::PhantomData;

use crate::{numbers::Number, si::BaseUnit};

pub struct Exp<U: BaseUnit, E: Number> {
    _data: PhantomData<(U, E)>,
}

pub trait Multiply {}

pub struct Mult<E, M: Multiply> {
    _data: PhantomData<(E, M)>,
}

impl Multiply for () {}
impl<E, M: Multiply> Multiply for Mult<E, M> {}
