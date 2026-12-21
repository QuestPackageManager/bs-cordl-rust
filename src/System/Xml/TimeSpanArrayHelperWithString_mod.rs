use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+TimeSpanArrayHelperWithString")]
cordl_type! {
    #[il2cpp("System.Xml", "TimeSpanArrayHelperWithString", feature = "System+Xml+TimeSpanArrayHelperWithString")]
    class TimeSpanArrayHelperWithString: crate::System::Xml::ArrayHelper_2<__il::Gc<__il::Il2CppString>, crate::System::TimeSpan> {
        methods {
            ctor fn New();
            virtual(4) fn ReadArray(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32;
            virtual(5) fn WriteArray(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
