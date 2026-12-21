use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+DecimalArrayHelperWithDictionaryString")]
cordl_type! {
    #[il2cpp("System.Xml", "DecimalArrayHelperWithDictionaryString", feature = "System+Xml+DecimalArrayHelperWithDictionaryString")]
    class DecimalArrayHelperWithDictionaryString: crate::System::Xml::ArrayHelper_2<__il::Gc<crate::System::Xml::XmlDictionaryString>, crate::System::Decimal> {
        methods {
            ctor fn New();
            virtual(4) fn ReadArray(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32;
            virtual(5) fn WriteArray(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
