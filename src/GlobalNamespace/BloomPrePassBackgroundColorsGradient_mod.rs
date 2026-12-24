use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradient")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradient", feature = "BloomPrePassBackgroundColorsGradient")]
    class BloomPrePassBackgroundColorsGradient: crate::GlobalNamespace::BloomPrePassBackgroundTextureGradient, marker = UnityObject {
        fields {
            pub _elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient_Element>>>,
        }
        types {
            #[cfg(feature = "BloomPrePassBackgroundColorsGradient+Element")]
            pub Element = crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient_Element;
        }
        methods {
            inst fn EvaluateColor(t: f32) -> crate::UnityEngine::Color;
            ctor fn New();
            virtual(8) fn UpdatePixels(pixels: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Color32>, numberOfPixels: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_elements() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient_Element>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradient+Element")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradient/Element", feature = "BloomPrePassBackgroundColorsGradient+Element")]
    class BloomPrePassBackgroundColorsGradient_Element: __il::Il2CppObject {
        fields {
            pub color: crate::UnityEngine::Color,
            pub startT: f32,
            pub exp: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
