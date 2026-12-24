use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LineLightManager")]
cordl_type! {
    #[il2cpp("", "LineLightManager", feature = "LineLightManager")]
    class LineLightManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _dirs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _dirLengths: __il::Gc<__il::Il2CppArray<f32>>,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
        }
        consts {
            kMaxNumberOfLights: i32 = 4i32;
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
