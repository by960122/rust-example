#[derive(Debug)]
pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

pub fn next(light: &TrafficLight) -> TrafficLight {
    match light {
        TrafficLight::Red => TrafficLight::Green,
        TrafficLight::Green => TrafficLight::Yellow,
        TrafficLight::Yellow => TrafficLight::Red,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_cycle() {
        assert!(matches!(next(&TrafficLight::Red), TrafficLight::Green));
        assert!(matches!(next(&TrafficLight::Green), TrafficLight::Yellow));
        assert!(matches!(next(&TrafficLight::Yellow), TrafficLight::Red));
    }

    #[test]
    fn test_full_loop_returns_to_start() {
        let mut light = TrafficLight::Red;
        for _ in 0..3 {
            light = next(&light);
        }
        assert!(matches!(light, TrafficLight::Red));
    }
}
