use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+VectorImageManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "VectorImageManager", feature = "UnityEngine+UIElements+UIR+VectorImageManager")]
    class VectorImageManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>,
            pub m_Registered: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VectorImage>, __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageRenderInfo>>>,
            pub m_RenderInfoPool: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageRenderInfoPool>,
            pub m_GradientRemapPool: __il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemapPool>,
            pub m_GradientSettingsAtlas: __il::Gc<crate::UnityEngine::UIElements::UIR::GradientSettingsAtlas>,
            pub m_LoggedExhaustedSettingsAtlas: bool,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn AddUser(vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, context: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemap>;
            inst fn Commit();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn Register(vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, context: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageRenderInfo>;
            inst fn RemoveUser(vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn Unregister(vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, renderInfo: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageRenderInfo>);
            inst fn _ctor(atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>) = ".ctor";
            inst fn get_atlas() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
