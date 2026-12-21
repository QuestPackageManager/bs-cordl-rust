use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrueOverdraw+TrueOverdraw")]
cordl_type! {
    #[il2cpp("TrueOverdraw", "TrueOverdraw", feature = "TrueOverdraw+TrueOverdraw")]
    class TrueOverdraw: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _overdrawType_k__BackingField: crate::TrueOverdraw::TrueOverdraw_OverdrawType,
            pub _renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>,
            pub _cachedSharedMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>>>,
            pub _cachedMaterialInstances: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>>>,
        }
        consts {
            kOverdrawViewKeyword: &'static str = "OVERDRAW_VIEW";
        }
        types {
            #[cfg(feature = "TrueOverdraw+TrueOverdraw+OverdrawType")]
            pub OverdrawType = crate::TrueOverdraw::TrueOverdraw_OverdrawType;
        }
        methods {
            inst fn Disable();
            inst fn Dispose();
            inst fn Enable();
            ctor fn New(renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>);
            static fn ResolveRendererColor(renderer: __il::Gc<crate::UnityEngine::Renderer>, material: __il::Gc<crate::UnityEngine::Material>) -> crate::UnityEngine::Color;
            static fn SetGlobalFloats(trueOverdraw: f32, opaque: f32, transparent: f32);
            static fn SetMaterialValues(material: __il::Gc<crate::UnityEngine::Material>, color: crate::UnityEngine::Color);
            static fn SetOverdrawValues(opaque: f32, transparent: f32);
            inst fn ShowEverything();
            inst fn ShowOnlyOpaque();
            inst fn ShowOnlyTransparent();
            inst fn _ctor(renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>) = ".ctor";
            inst fn get_hasStaleRenderers() -> bool;
            inst fn get_overdrawType() -> crate::TrueOverdraw::TrueOverdraw_OverdrawType;
            inst fn get_renderersLength() -> i32;
            inst fn set_overdrawType(value: crate::TrueOverdraw::TrueOverdraw_OverdrawType);
        }
    }
}
#[cfg(feature = "cordl_class_TrueOverdraw+TrueOverdraw+OverdrawType")]
cordl_type! {
    #[il2cpp("TrueOverdraw", "TrueOverdraw/OverdrawType")]
    enum TrueOverdraw_OverdrawType: i32 {
        Everything = 3i32,
        None = 0i32,
        Opaque = 2i32,
        Transparent = 1i32,
    }
}
