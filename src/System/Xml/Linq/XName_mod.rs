use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XName")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XName", feature = "System+Xml+Linq+XName")]
    class XName: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::Xml::Linq::XName>>,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _ns: __il::Gc<crate::System::Xml::Linq::XNamespace>,
            pub _localName: __il::Gc<__il::Il2CppString>,
            pub _hashCode: i32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn Get_Il2CppString0(expandedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XName> = "Get";
            static fn Get_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XName> = "Get";
            ctor fn New_1();
            ctor fn New_XNamespace_Il2CppString0(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>, localName: __il::Gc<__il::Il2CppString>);
            inst fn System_IEquatable_System_Xml_Linq_XName__Equals(other: __il::Gc<crate::System::Xml::Linq::XName>) -> bool = "System.IEquatable<System.Xml.Linq.XName>.Equals";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_XNamespace_Il2CppString0(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>, localName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            inst fn get_NamespaceName() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Xml::Linq::XName>, right: __il::Gc<crate::System::Xml::Linq::XName>) -> bool;
            static fn op_Implicit(expandedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XName>;
        }
    }
}
