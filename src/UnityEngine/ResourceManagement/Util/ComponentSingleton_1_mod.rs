use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+ComponentSingleton_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "ComponentSingleton`1", feature = "UnityEngine+ResourceManagement+Util+ComponentSingleton_1")]
    class ComponentSingleton_1<T>: crate::UnityEngine::MonoBehaviour, contract = ComponentSingleton_1_Methods, marker = UnityObject {
        methods {
            inst fn Awake();
            static fn CreateNewSingleton() -> T;
            static fn DestroySingleton();
            static fn FindInstance() -> T;
            virtual(4) fn GetGameObjectName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Exists() -> bool;
            static fn get_Instance() -> T;
        }
    }
}
