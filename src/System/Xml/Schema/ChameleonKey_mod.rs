use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ChameleonKey")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ChameleonKey", feature = "System+Xml+Schema+ChameleonKey")]
    class ChameleonKey: __il::Il2CppObject {
        fields {
            pub targetNS: __il::Gc<__il::Il2CppString>,
            pub chameleonLocation: __il::Gc<crate::System::Uri>,
            pub originalSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub hashCode: i32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(ns: __il::Gc<__il::Il2CppString>, originalSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn _ctor(ns: __il::Gc<__il::Il2CppString>, originalSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) = ".ctor";
        }
    }
}
