use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathException")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathException", feature = "System+Xml+XPath+XPathException")]
    class XPathException: crate::System::SystemException {
        fields {
            pub res: __il::Gc<__il::Il2CppString>,
            pub args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateMessage(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn Create_Il2CppString0(res: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XPath::XPathException> = "Create";
            static fn Create_Il2CppString1(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XPath::XPathException> = "Create";
            static fn Create_Il2CppString_Il2CppString2(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XPath::XPathException> = "Create";
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_1();
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppArray3(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_Il2CppString_Il2CppArray_Exception4(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, inner: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray3(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Exception4(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, inner: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
