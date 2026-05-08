pub trait Bool {}

#[derive(Default)]
pub struct True {}
#[derive(Default)]
pub struct False {}

impl Bool for True {}
impl Bool for False {}

pub trait Invert {
    type Result: Bool;
}

impl Invert for True {
    type Result = False;
}

impl Invert for False {
    type Result = True;
}

pub type Not<T> = <T as Invert>::Result;
