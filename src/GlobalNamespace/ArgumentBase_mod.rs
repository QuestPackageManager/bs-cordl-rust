use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ArgumentBase")]
cordl_type! {
    #[il2cpp("", "ArgumentBase", feature = "ArgumentBase")]
    class ArgumentBase: __il::Il2CppObject, contract = ArgumentBase_Methods {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub description: __il::Gc<__il::Il2CppString>,
            pub valueType: __il::Gc<crate::System::Type>,
            pub _autocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _autocompleteValuesProvider: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>,
        }
        methods {
            ctor fn New();
            abstract(6) fn Reset();
            inst fn SetAutocompleteValuesProvider(autocompleteValuesProvider: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>);
            abstract(5) fn TryParseWithValue(inValue: __il::Gc<__il::Il2CppString>, outError: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_autocompleteValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            abstract(4) fn get_isOptional() -> bool;
            inst fn get_supportsAutocomplete() -> bool;
            inst fn set_autocompleteValues(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
