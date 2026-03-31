#![no_std]
pub trait Circuit{
    type Wire;
    fn input(&mut self) -> Self::Wire;
    fn output(&mut self, wire: Self::Wire);
}
pub trait AddCircuit: Circuit{
    fn add(&mut self, a: Self::Wire, b: Self::Wire) -> Self::Wire;
}
pub trait MulCircuit: Circuit{
    fn mul(&mut self, a: Self::Wire, b: Self::Wire) -> Self::Wire;
}
pub trait OracleCircuit<T,O>: Circuit{
    fn oracle(&mut self, input: T) -> O;
}