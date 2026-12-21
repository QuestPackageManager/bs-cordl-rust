use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SpecialTypeDataContract", feature = "System+Runtime+Serialization+SpecialTypeDataContract")]
    class SpecialTypeDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper")]
            pub SpecialTypeDataContractCriticalHelper = crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper;
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = ".ctor";
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SpecialTypeDataContract/SpecialTypeDataContractCriticalHelper", feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper")]
    class SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = ".ctor";
        }
    }
}
