use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlLayoutAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlLayoutAttribute", feature = "UnityEngine+InputSystem+Layouts+InputControlLayoutAttribute")]
    class InputControlLayoutAttribute: crate::System::Attribute {
        fields {
            pub _stateType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _stateFormat_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _commonUsages_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _variants_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _isNoisy_k__BackingField: bool,
            pub canRunInBackgroundInternal: crate::System::Nullable_1<bool>,
            pub updateBeforeRenderInternal: crate::System::Nullable_1<bool>,
            pub _isGenericTypeOfDevice_k__BackingField: bool,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _hideInUI_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_canRunInBackground() -> bool;
            inst fn get_commonUsages() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_hideInUI() -> bool;
            inst fn get_isGenericTypeOfDevice() -> bool;
            inst fn get_isNoisy() -> bool;
            inst fn get_stateFormat() -> __il::Gc<__il::Il2CppString>;
            inst fn get_stateType() -> __il::Gc<crate::System::Type>;
            inst fn get_updateBeforeRender() -> bool;
            inst fn get_variants() -> __il::Gc<__il::Il2CppString>;
            inst fn set_canRunInBackground(value: bool);
            inst fn set_commonUsages(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_description(value: __il::Gc<__il::Il2CppString>);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_hideInUI(value: bool);
            inst fn set_isGenericTypeOfDevice(value: bool);
            inst fn set_isNoisy(value: bool);
            inst fn set_stateFormat(value: __il::Gc<__il::Il2CppString>);
            inst fn set_stateType(value: __il::Gc<crate::System::Type>);
            inst fn set_updateBeforeRender(value: bool);
            inst fn set_variants(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
