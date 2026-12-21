use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerlinNoise")]
cordl_type! {
    #[il2cpp("", "PerlinNoise", feature = "PerlinNoise")]
    class PerlinNoise: __il::Il2CppObject {
        methods {
            static fn Fade(t: f32) -> f32;
            static fn Grad3D(hash: i32, x: f32, y: f32, z: f32) -> f32;
            static fn Inc(num: i32, repeat: i32) -> i32;
            static fn Lerp(a: f32, b: f32, x: f32) -> f32;
            ctor fn New();
            static fn OctavePerlin3D(x: f32, y: f32, z: f32, octaves: i32, persistence: f32, repeat: i32) -> f32;
            static fn Perlin3D(x: f32, y: f32, z: f32, repeat: i32) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
