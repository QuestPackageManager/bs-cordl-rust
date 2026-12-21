use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Metadata+SoapTypeAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Metadata", "SoapTypeAttribute", feature = "System+Runtime+Remoting+Metadata+SoapTypeAttribute")]
    class SoapTypeAttribute: crate::System::Runtime::Remoting::Metadata::SoapAttribute {
        fields {
            pub _useAttribute: bool,
            pub _xmlElementName: __il::Gc<__il::Il2CppString>,
            pub _xmlNamespace: __il::Gc<__il::Il2CppString>,
            pub _xmlTypeName: __il::Gc<__il::Il2CppString>,
            pub _xmlTypeNamespace: __il::Gc<__il::Il2CppString>,
            pub _isType: bool,
            pub _isElement: bool,
        }
        methods {
            ctor fn New();
            virtual(9) fn SetReflectionObject(reflectionObject: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsInteropXmlElement() -> bool;
            inst fn get_IsInteropXmlType() -> bool;
            virtual(7) fn get_UseAttribute() -> bool;
            inst fn get_XmlElementName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_XmlNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlTypeNamespace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
