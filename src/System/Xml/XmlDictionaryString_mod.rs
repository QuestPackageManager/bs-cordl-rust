use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryString")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryString", feature = "System+Xml+XmlDictionaryString")]
    class XmlDictionaryString: __il::Il2CppObject {
        fields {
            pub dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>,
            pub value: __il::Gc<__il::Il2CppString>,
            pub key: i32,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlDictionaryString+EmptyStringDictionary")]
            pub EmptyStringDictionary = crate::System::Xml::XmlDictionaryString_EmptyStringDictionary;
        }
        methods {
            static fn GetString(s: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, value: __il::Gc<__il::Il2CppString>, key: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToUTF8() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, value: __il::Gc<__il::Il2CppString>, key: i32) = ".ctor";
            inst fn get_Dictionary() -> __il::Gc<crate::System::Xml::IXmlDictionary>;
            static fn get_Empty() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_Key() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryString+EmptyStringDictionary")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryString/EmptyStringDictionary", feature = "System+Xml+XmlDictionaryString+EmptyStringDictionary")]
    class XmlDictionaryString_EmptyStringDictionary: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlDictionary,
        }
        fields {
            pub empty: __il::Gc<crate::System::Xml::XmlDictionaryString>,
        }
        methods {
            ctor fn New();
            inst fn TryLookup_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            inst fn TryLookup_i32_0(key: i32, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            inst fn _ctor() = ".ctor";
            inst fn get_EmptyString() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
        }
    }
}
