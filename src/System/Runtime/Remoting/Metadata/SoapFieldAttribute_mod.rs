use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Metadata+SoapFieldAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Metadata", "SoapFieldAttribute", feature = "System+Runtime+Remoting+Metadata+SoapFieldAttribute")]
    class SoapFieldAttribute: crate::System::Runtime::Remoting::Metadata::SoapAttribute {
        fields {
            pub _elementName: __il::Gc<__il::Il2CppString>,
            pub _isElement: bool,
        }
        methods {
            inst fn IsInteropXmlElement() -> bool;
            ctor fn New();
            virtual(9) fn SetReflectionObject(reflectionObject: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_XmlElementName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
