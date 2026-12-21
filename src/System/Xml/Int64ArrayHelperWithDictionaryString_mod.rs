use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Int64ArrayHelperWithDictionaryString")]
cordl_type! {
    #[il2cpp("System.Xml", "Int64ArrayHelperWithDictionaryString", feature = "System+Xml+Int64ArrayHelperWithDictionaryString")]
    class Int64ArrayHelperWithDictionaryString: crate::System::Xml::ArrayHelper_2<__il::Gc<crate::System::Xml::XmlDictionaryString>, i64> {
        methods {
            ctor fn New();
            virtual(4) fn ReadArray(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32;
            virtual(5) fn WriteArray(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
