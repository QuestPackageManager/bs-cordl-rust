use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XNamespace")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XNamespace", feature = "System+Xml+Linq+XNamespace")]
    class XNamespace: __il::Il2CppObject {
        fields {
            pub _namespaceName: __il::Gc<__il::Il2CppString>,
            pub _hashCode: i32,
            pub _names: __il::Gc<crate::System::Xml::Linq::XHashtable_1<__il::Gc<crate::System::Xml::Linq::XName>>>,
        }
        methods {
            static fn EnsureNamespace(refNmsp: __il::ByRefMut<__il::Gc<crate::System::WeakReference>>, namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ExtractLocalName(n: __il::Gc<crate::System::Xml::Linq::XName>) -> __il::Gc<__il::Il2CppString>;
            static fn ExtractNamespace(r: __il::Gc<crate::System::WeakReference>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XName> = "GetName";
            inst fn GetName_i32_i32_1(localName: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> __il::Gc<crate::System::Xml::Linq::XName> = "GetName";
            static fn Get_Il2CppString0(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XNamespace> = "Get";
            static fn Get_i32_i32_1(namespaceName: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> __il::Gc<crate::System::Xml::Linq::XNamespace> = "Get";
            ctor fn New(namespaceName: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(namespaceName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_NamespaceName() -> __il::Gc<__il::Il2CppString>;
            static fn get_None() -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            static fn get_Xml() -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            static fn get_Xmlns() -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            static fn op_Equality(left: __il::Gc<crate::System::Xml::Linq::XNamespace>, right: __il::Gc<crate::System::Xml::Linq::XNamespace>) -> bool;
            static fn op_Implicit(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
            static fn op_Inequality(left: __il::Gc<crate::System::Xml::Linq::XNamespace>, right: __il::Gc<crate::System::Xml::Linq::XNamespace>) -> bool;
        }
    }
}
