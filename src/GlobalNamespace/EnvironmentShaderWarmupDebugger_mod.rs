use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentShaderWarmupDebugger")]
cordl_type! {
    #[il2cpp("", "EnvironmentShaderWarmupDebugger", feature = "EnvironmentShaderWarmupDebugger")]
    class EnvironmentShaderWarmupDebugger: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
            crate::Zenject::ILateTickable,
        }
        fields {
            pub _renderersThatWereNotRendered: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Renderer>>>,
            pub _materialsThatWereNotRendered: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Material>>>,
            pub _reusableStringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _allMaterialVariantHashes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn FullMaterialLookup();
            inst fn GetGameObjectPath(obj: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn Initialize();
            inst fn JustRenderersAndInitialMaterials();
            inst fn LateTick();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
