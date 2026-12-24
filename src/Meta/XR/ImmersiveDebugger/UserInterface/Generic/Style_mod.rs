use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Style")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Style", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Style")]
    class Style: crate::UnityEngine::ScriptableObject, contract = Style_Methods, marker = UnityObject {
        fields {
            pub _instantiated: bool,
        }
        methods {
            static fn Default<T>() -> T;
            static fn Instantiate<T>(name: __il::Gc<__il::Il2CppString>) -> T;
            static fn Load<T>(name: __il::Gc<__il::Il2CppString>) -> T;
            ctor fn New();
            static fn Path<T>() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Instantiated() -> bool;
        }
    }
}
