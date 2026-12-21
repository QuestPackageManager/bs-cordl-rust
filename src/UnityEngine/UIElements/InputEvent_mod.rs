use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+InputEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "InputEvent", feature = "UnityEngine+UIElements+InputEvent")]
    class InputEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::InputEvent>> {
        fields {
            pub _previousData_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _newData_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetPooled(previousData: __il::Gc<__il::Il2CppString>, newData: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::InputEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_newData(value: __il::Gc<__il::Il2CppString>);
            inst fn set_previousData(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
