use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LookDev+StageRuntimeInterface")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.LookDev", "StageRuntimeInterface", feature = "UnityEngine+Rendering+LookDev+StageRuntimeInterface")]
    class StageRuntimeInterface: __il::Il2CppObject {
        fields {
            pub m_AddGameObject: __il::Gc<crate::System::Func_2<bool, __il::Gc<crate::UnityEngine::GameObject>>>,
            pub m_GetCamera: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_GetSunLight: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Light>>>,
            pub SRPData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddGameObject(persistent: bool) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(AddGameObject: __il::Gc<crate::System::Func_2<bool, __il::Gc<crate::UnityEngine::GameObject>>>, GetCamera: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Camera>>>, GetSunLight: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Light>>>);
            inst fn _ctor(AddGameObject: __il::Gc<crate::System::Func_2<bool, __il::Gc<crate::UnityEngine::GameObject>>>, GetCamera: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Camera>>>, GetSunLight: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::Light>>>) = ".ctor";
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_sunLight() -> __il::Gc<crate::UnityEngine::Light>;
        }
    }
}
