use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Assets+OVR+Scripts+RangedRecord")]
cordl_type! {
    #[il2cpp("Assets.OVR.Scripts", "RangedRecord", feature = "Assets+OVR+Scripts+RangedRecord")]
    class RangedRecord: crate::Assets::OVR::Scripts::Record {
        fields {
            pub value: f32,
            pub min: f32,
            pub max: f32,
        }
        methods {
            ctor fn New(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, val: f32, minVal: f32, maxVal: f32);
            inst fn _ctor(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, val: f32, minVal: f32, maxVal: f32) = ".ctor";
        }
    }
}
