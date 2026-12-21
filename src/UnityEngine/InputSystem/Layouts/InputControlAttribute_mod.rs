use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputControlAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputControlAttribute", feature = "UnityEngine+InputSystem+Layouts+InputControlAttribute")]
    class InputControlAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _layout_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _variants_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _format_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _usage_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _usages_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _parameters_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _processors_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _alias_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _aliases_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _useStateFrom_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _bit_k__BackingField: u32,
            pub _offset_k__BackingField: u32,
            pub _sizeInBits_k__BackingField: u32,
            pub _arraySize_k__BackingField: i32,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _shortDisplayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _noisy_k__BackingField: bool,
            pub _synthetic_k__BackingField: bool,
            pub _dontReset_k__BackingField: bool,
            pub _defaultState_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _minValue_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _maxValue_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_alias() -> __il::Gc<__il::Il2CppString>;
            inst fn get_aliases() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_arraySize() -> i32;
            inst fn get_bit() -> u32;
            inst fn get_defaultState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_dontReset() -> bool;
            inst fn get_format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_layout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_maxValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_minValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_noisy() -> bool;
            inst fn get_offset() -> u32;
            inst fn get_parameters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_processors() -> __il::Gc<__il::Il2CppString>;
            inst fn get_shortDisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sizeInBits() -> u32;
            inst fn get_synthetic() -> bool;
            inst fn get_usage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_usages() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_useStateFrom() -> __il::Gc<__il::Il2CppString>;
            inst fn get_variants() -> __il::Gc<__il::Il2CppString>;
            inst fn set_alias(value: __il::Gc<__il::Il2CppString>);
            inst fn set_aliases(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_arraySize(value: i32);
            inst fn set_bit(value: u32);
            inst fn set_defaultState(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_dontReset(value: bool);
            inst fn set_format(value: __il::Gc<__il::Il2CppString>);
            inst fn set_layout(value: __il::Gc<__il::Il2CppString>);
            inst fn set_maxValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_minValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_noisy(value: bool);
            inst fn set_offset(value: u32);
            inst fn set_parameters(value: __il::Gc<__il::Il2CppString>);
            inst fn set_processors(value: __il::Gc<__il::Il2CppString>);
            inst fn set_shortDisplayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_sizeInBits(value: u32);
            inst fn set_synthetic(value: bool);
            inst fn set_usage(value: __il::Gc<__il::Il2CppString>);
            inst fn set_usages(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_useStateFrom(value: __il::Gc<__il::Il2CppString>);
            inst fn set_variants(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
