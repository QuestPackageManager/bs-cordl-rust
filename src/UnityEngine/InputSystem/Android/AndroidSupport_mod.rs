use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidSupport", feature = "UnityEngine+InputSystem+Android+AndroidSupport")]
    class AndroidSupport: __il::Il2CppObject {
        consts {
            kAndroidInterface: &'static str = "Android";
        }
        methods {
            static fn Initialize();
            ctor fn New();
            static fn OnFindLayoutForDevice(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, matchedLayout: __il::Gc<__il::Il2CppString>, executeCommandDelegate: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
