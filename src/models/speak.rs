pub trait Speak {
    fn speak(&self) -> String;
}

#[derive(Debug, PartialEq)]
pub struct Dog {
    name: String,
}

impl Dog {
    pub fn new(n: String) -> Self {
        Self { name: n }
    }
}

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{}: 汪汪!", self.name)
    }
}

#[derive(Debug, PartialEq)]
pub struct Cat {
    name: String,
}

impl Cat {
    pub fn new(n: String) -> Self {
        Self { name: n }
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{}: 喵~", self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dog_speak() {
        let dog = Dog::new(String::from("旺财"));
        assert_eq!(dog.speak(), "旺财: 汪汪!");
    }

    #[test]
    fn test_cat_speak() {
        let cat = Cat::new(String::from("咪咪"));
        assert_eq!(cat.speak(), "咪咪: 喵~");
    }

    #[test]
    fn test_trait_object_dispatch() {
        // 异质集合：同一 Vec 装不同具体类型，运行期动态分发
        let animals: Vec<Box<dyn Speak>> = vec![
            Box::new(Dog::new(String::from("旺财"))),
            Box::new(Cat::new(String::from("咪咪"))),
        ];
        let sounds: Vec<String> = animals.iter().map(|a| a.speak()).collect();
        assert_eq!(sounds, vec!["旺财: 汪汪!", "咪咪: 喵~"]);
    }

    #[test]
    fn test_dog_partial_eq() {
        assert_eq!(Dog::new(String::from("aa")), Dog::new(String::from("aa")));
        assert_ne!(Dog::new(String::from("aa")), Dog::new(String::from("bb")));
    }
}
