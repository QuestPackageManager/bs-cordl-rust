use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Metadata+SoapAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Metadata", "SoapAttribute", feature = "System+Runtime+Remoting+Metadata+SoapAttribute")]
    class SoapAttribute: crate::System::Attribute {
        fields {
            pub _useAttribute: bool,
            pub ProtXmlNamespace: __il::Gc<__il::Il2CppString>,
            pub ReflectInfo: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            virtual(9) fn SetReflectionObject(reflectionObject: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_UseAttribute() -> bool;
            virtual(8) fn get_XmlNamespace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
