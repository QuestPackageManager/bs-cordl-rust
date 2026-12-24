use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ArrayHelper_2")]
cordl_type! {
    #[il2cpp("System.Xml", "ArrayHelper`2", feature = "System+Xml+ArrayHelper_2")]
    class ArrayHelper_2<TArgument, TArray>: __il::Il2CppObject, contract = ArrayHelper_2_Methods {
        methods {
            ctor fn New();
            abstract(4) fn ReadArray_Il2CppArray_i32_i32_1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: TArgument, namespaceUri: TArgument, array: __il::Gc<__il::Il2CppArray<TArray>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_i32_0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: TArgument, namespaceUri: TArgument, maxArrayLength: i32) -> __il::Gc<__il::Il2CppArray<TArray>> = "ReadArray";
            abstract(5) fn WriteArray_Il2CppArray_i32_i32_1(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: TArgument, namespaceUri: TArgument, array: __il::Gc<__il::Il2CppArray<TArray>>, offset: i32, count: i32) = "WriteArray";
            inst fn WriteArray_XmlDictionaryReader0(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, prefix: __il::Gc<__il::Il2CppString>, localName: TArgument, namespaceUri: TArgument, reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>) = "WriteArray";
            inst fn _ctor() = ".ctor";
        }
    }
}
