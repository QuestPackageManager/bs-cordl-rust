use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Metadata+SoapMethodAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Metadata", "SoapMethodAttribute", feature = "System+Runtime+Remoting+Metadata+SoapMethodAttribute")]
    class SoapMethodAttribute: crate::System::Runtime::Remoting::Metadata::SoapAttribute {
        fields {
            pub _responseElement: __il::Gc<__il::Il2CppString>,
            pub _responseNamespace: __il::Gc<__il::Il2CppString>,
            pub _returnElement: __il::Gc<__il::Il2CppString>,
            pub _soapAction: __il::Gc<__il::Il2CppString>,
            pub _useAttribute: bool,
            pub _namespace: __il::Gc<__il::Il2CppString>,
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
