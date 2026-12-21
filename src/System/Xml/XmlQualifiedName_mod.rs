use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlQualifiedName")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlQualifiedName", feature = "System+Xml+XmlQualifiedName")]
    class XmlQualifiedName: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub hash: i32,
        }
        types {
            #[cfg(feature = "System+Xml+XmlQualifiedName+HashCodeOfStringDelegate")]
            pub HashCodeOfStringDelegate = crate::System::Xml::XmlQualifiedName_HashCodeOfStringDelegate;
        }
        methods {
            inst fn Atomize(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn Clone() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetHashCodeDelegate() -> __il::Gc<crate::System::Xml::XmlQualifiedName_HashCodeOfStringDelegate>;
            static fn GetHashCodeOfString(s: __il::Gc<__il::Il2CppString>, length: i32, additionalEntropy: i64) -> i32;
            inst fn Init(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            static fn IsRandomizedHashingDisabled() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            static fn Parse(s: __il::Gc<__il::Il2CppString>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn SetNamespace(ns: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn Verify();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(a: __il::Gc<crate::System::Xml::XmlQualifiedName>, b: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            static fn op_Inequality(a: __il::Gc<crate::System::Xml::XmlQualifiedName>, b: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlQualifiedName+HashCodeOfStringDelegate")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlQualifiedName/HashCodeOfStringDelegate", feature = "System+Xml+XmlQualifiedName+HashCodeOfStringDelegate")]
    class XmlQualifiedName_HashCodeOfStringDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(s: __il::Gc<__il::Il2CppString>, sLen: i32, additionalEntropy: i64) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
