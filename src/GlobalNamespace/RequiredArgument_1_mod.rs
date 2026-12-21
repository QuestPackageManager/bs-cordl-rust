use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RequiredArgument_1")]
cordl_type! {
    #[il2cpp("", "RequiredArgument`1", feature = "RequiredArgument_1")]
    class RequiredArgument_1<T>: crate::GlobalNamespace::ArgumentBase {
        fields {
            pub _value: T,
            pub _hasValue: bool,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, autocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            virtual(6) fn Reset();
            inst fn SetAutocompleteValues(newAutocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn TryParseWithValue(inValue: __il::Gc<__il::Il2CppString>, outError: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, autocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_hasValue() -> bool;
            virtual(4) fn get_isOptional() -> bool;
            inst fn get_value() -> T;
            static fn op_Implicit(argument: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<T>>) -> T;
        }
    }
}
