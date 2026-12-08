use godot::classes::Texture2D;
use godot::prelude::*;
use godot::{
    classes::{HBoxContainer, IHBoxContainer},
    obj::Base,
    register::{GodotClass, godot_api},
};

#[derive(GodotClass)]
#[class(base=HBoxContainer)]

struct HungerBar {
    #[export]
    hunger: u32,
    #[export]
    full: Option<Gd<Texture2D>>,

    #[export]
    half: Option<Gd<Texture2D>>,

    #[export]
    empty: Option<Gd<Texture2D>>,
}

#[godot_api]
impl IHBoxContainer for HungerBar {
    fn init(base: Base<HBoxContainer>) -> Self {
        HungerBar {
            hunger: 20,
            full: None,
            half: None,
            empty: None,
        }
    }

    fn process(&mut self, delta: f64) {
        self.refresh()
    }
}

impl HungerBar {
    fn refresh(&self) {
        // self.hunger
    }
}

#[test]
fn test_refresh() {}
