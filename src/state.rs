pub trait State: Clone {
    fn objective(&self) -> f64;
}
