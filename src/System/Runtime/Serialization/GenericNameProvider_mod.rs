use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+GenericNameProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "GenericNameProvider", feature = "System+Runtime+Serialization+GenericNameProvider")]
    class GenericNameProvider: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IGenericNameProvider,
        }
        fields {
            pub genericTypeName: __il::Gc<__il::Il2CppString>,
            pub genericParams: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub nestedParamCounts: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>,
        }
        methods {
            inst fn GetGenericTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNamespaces() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNestedParameterCounts() -> __il::Gc<crate::System::Collections::Generic::IList_1<i32>>;
            inst fn GetParameterCount() -> i32;
            inst fn GetParameterName(paramIndex: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStableName(i: i32) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            ctor fn New_Il2CppString_Il2CppArray1(genericTypeName: __il::Gc<__il::Il2CppString>, genericParams: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppString_Il2CppArray1(genericTypeName: __il::Gc<__il::Il2CppString>, genericParams: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ParametersFromBuiltInNamespaces() -> bool;
        }
    }
}
