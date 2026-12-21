use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ExtensionDataObject")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ExtensionDataObject", feature = "System+Runtime+Serialization+ExtensionDataObject")]
    class ExtensionDataObject: __il::Il2CppObject {
        fields {
            pub members: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ExtensionDataMember>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ExtensionDataMember>>>;
            inst fn set_Members(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ExtensionDataMember>>>);
        }
    }
}
