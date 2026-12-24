use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IExtensibleDataObject")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IExtensibleDataObject", feature = "System+Runtime+Serialization+IExtensibleDataObject")]
    interface IExtensibleDataObject, contract = IExtensibleDataObject_Methods {
        methods {
            virtual(0) fn get_ExtensionData() -> __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>;
            virtual(1) fn set_ExtensionData(value: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>);
        }
    }
}
