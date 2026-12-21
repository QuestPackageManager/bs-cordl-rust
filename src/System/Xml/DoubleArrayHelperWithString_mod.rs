use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+DoubleArrayHelperWithString")]
cordl_type! {
    #[il2cpp("System.Xml", "DoubleArrayHelperWithString", feature = "System+Xml+DoubleArrayHelperWithString")]
    class DoubleArrayHelperWithString: crate::System::Xml::ArrayHelper_2<__il::Gc<__il::Il2CppString>, f64> {
        methods {
            ctor fn New();
            virtual(4) fn ReadArray(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32;
            virtual(5) fn WriteArray(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
