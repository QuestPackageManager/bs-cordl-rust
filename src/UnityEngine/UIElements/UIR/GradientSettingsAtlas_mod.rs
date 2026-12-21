use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GradientSettingsAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GradientSettingsAtlas", feature = "UnityEngine+UIElements+UIR+GradientSettingsAtlas")]
    class GradientSettingsAtlas: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Length: i32,
            pub m_ElemWidth: i32,
            pub m_Allocator: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator>,
            pub m_Atlas: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_RawAtlas: crate::UnityEngine::UIElements::UIR::GradientSettingsAtlas_RawTexture,
            pub _disposed_k__BackingField: bool,
            pub _MustCommit_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+GradientSettingsAtlas+RawTexture")]
            pub RawTexture = crate::UnityEngine::UIElements::UIR::GradientSettingsAtlas_RawTexture;
        }
        methods {
            inst fn Add(count: i32) -> crate::UnityEngine::UIElements::UIR::Alloc;
            inst fn Commit();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(length: i32);
            inst fn PrepareAtlas();
            inst fn Remove(alloc: crate::UnityEngine::UIElements::UIR::Alloc);
            inst fn Reset();
            inst fn Write(alloc: crate::UnityEngine::UIElements::UIR::Alloc, settings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::GradientSettings>>, remap: __il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemap>);
            inst fn _ctor(length: i32) = ".ctor";
            inst fn get_MustCommit() -> bool;
            inst fn get_atlas() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_disposed() -> bool;
            inst fn get_length() -> i32;
            inst fn set_MustCommit(value: bool);
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GradientSettingsAtlas+RawTexture")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GradientSettingsAtlas/RawTexture", feature = "UnityEngine+UIElements+UIR+GradientSettingsAtlas+RawTexture")]
    struct GradientSettingsAtlas_RawTexture {
        fields {
            pub rgba: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>,
            pub width: i32,
            pub height: i32,
        }
        methods {
            inst fn WriteRawFloat4Packed(f0: f32, f1: f32, f2: f32, f3: f32, destX: i32, destY: i32);
            inst fn WriteRawInt2Packed(v0: i32, v1: i32, destX: i32, destY: i32);
        }
    }
}
