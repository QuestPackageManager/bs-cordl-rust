use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionary")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionary", feature = "System+Xml+XmlDictionary")]
    class XmlDictionary: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlDictionary,
        }
        fields {
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub strings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub nextId: i32,
        }
        methods {
            virtual(6) fn Add(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            virtual(8) fn TryLookup_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            virtual(7) fn TryLookup_i32_0(key: i32, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
        }
    }
}
