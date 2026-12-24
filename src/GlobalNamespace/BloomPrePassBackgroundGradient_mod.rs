use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundGradient")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundGradient", feature = "BloomPrePassBackgroundGradient")]
    class BloomPrePassBackgroundGradient: crate::GlobalNamespace::BloomPrePassBackgroundTextureGradient, marker = UnityObject {
        fields {
            pub _gradient: __il::Gc<crate::UnityEngine::Gradient>,
        }
        methods {
            ctor fn New();
            virtual(8) fn UpdatePixels(pixels: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Color32>, numberOfPixels: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
