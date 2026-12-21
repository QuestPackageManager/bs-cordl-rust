use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+SoapServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "SoapServices", feature = "System+Runtime+Remoting+SoapServices")]
    class SoapServices: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+Remoting+SoapServices+TypeInfo")]
            pub TypeInfo = crate::System::Runtime::Remoting::SoapServices_TypeInfo;
        }
        methods {
            static fn CodeXmlNamespaceForClrTypeNamespace(typeNamespace: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn EncodeNs(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetAssemblyName(mb: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNameKey(name: __il::Gc<__il::Il2CppString>, namspace: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetXmlElementForInteropType(_cordl_type: __il::Gc<crate::System::Type>, xmlElement: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, xmlNamespace: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn GetXmlNamespaceForMethodCall(mb: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<__il::Il2CppString>;
            static fn GetXmlNamespaceForMethodResponse(mb: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<__il::Il2CppString>;
            static fn GetXmlTypeForInteropType(_cordl_type: __il::Gc<crate::System::Type>, xmlType: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, xmlTypeNamespace: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn PreLoad_Assembly0(assembly: __il::Gc<crate::System::Reflection::Assembly>) = "PreLoad";
            static fn PreLoad_Type1(_cordl_type: __il::Gc<crate::System::Type>) = "PreLoad";
            static fn RegisterInteropXmlElement(xmlElement: __il::Gc<__il::Il2CppString>, xmlNamespace: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn RegisterInteropXmlType(xmlType: __il::Gc<__il::Il2CppString>, xmlTypeNamespace: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn get_XmlNsForClrTypeWithAssembly() -> __il::Gc<__il::Il2CppString>;
            static fn get_XmlNsForClrTypeWithNs() -> __il::Gc<__il::Il2CppString>;
            static fn get_XmlNsForClrTypeWithNsAndAssembly() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Remoting+SoapServices+TypeInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "SoapServices/TypeInfo", feature = "System+Runtime+Remoting+SoapServices+TypeInfo")]
    class SoapServices_TypeInfo: __il::Il2CppObject {
        fields {
            pub Attributes: __il::Gc<crate::System::Collections::Hashtable>,
            pub Elements: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
