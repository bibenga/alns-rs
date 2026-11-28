use crate::{State, StoppingCriterion};
use rand::Rng;
use std::error::Error;

pub struct MultipleStoppingCriterions<S: State> {
    criterions: Vec<Box<dyn StoppingCriterion<S>>>,
}

impl<S: State> MultipleStoppingCriterions<S> {
    pub fn new(criterions: Vec<Box<dyn StoppingCriterion<S>>>) -> Self {
        assert!(!criterions.is_empty(), "no criterias were specified");
        Self { criterions }
    }

    pub fn add_criterion<C: StoppingCriterion<S> + 'static>(&mut self, criterion: C) {
        self.criterions.push(Box::new(criterion));
    }
}

impl<S: State> StoppingCriterion<S> for MultipleStoppingCriterions<S> {
    fn done(&mut self, rng: &mut dyn Rng, best: &S, current: &S) -> Result<bool, Box<dyn Error>> {
        assert!(!self.criterions.is_empty(), "no criterias were specified");
        for c in self.criterions.iter_mut() {
            if c.done(rng, best, current)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[macro_export]
macro_rules! stopping_criterions {
    ($($c:expr),* $(,)?) => {
        $crate::stop::multi::MultipleStoppingCriterions::new(::std::vec![
            $(::std::boxed::Box::new($c) as ::std::boxed::Box<dyn $crate::StoppingCriterion<_>>),*
        ])
    };
}
