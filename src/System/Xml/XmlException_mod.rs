use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlException")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlException", feature = "System+Xml+XmlException")]
    class XmlException: crate::System::SystemException {
        fields {
            pub res: __il::Gc<__il::Il2CppString>,
            pub args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub lineNumber: i32,
            pub linePosition: i32,
            pub sourceUri: __il::Gc<__il::Il2CppString>,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn BuildCharExceptionArgs_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, length: i32, invCharIndex: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "BuildCharExceptionArgs";
            static fn BuildCharExceptionArgs_Il2CppChar_Il2CppChar2(invChar: __il::Il2CppChar, nextChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "BuildCharExceptionArgs";
            static fn BuildCharExceptionArgs_Il2CppString_i32_0(data: __il::Gc<__il::Il2CppString>, invCharIndex: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "BuildCharExceptionArgs";
            static fn CreateMessage(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineNumber: i32, linePosition: i32) -> __il::Gc<__il::Il2CppString>;
            static fn FormatUserMessage(message: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_1();
            ctor fn New_Il2CppString2(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Exception_i32_i32_Il2CppString5(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppArray6(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_Il2CppString_Il2CppArray_Exception_i32_i32_17(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppArray_Exception_i32_i32_Il2CppString18(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppArray_IXmlLineInfo11(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>);
            ctor fn New_Il2CppString_Il2CppArray_IXmlLineInfo_Il2CppString12(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppArray_i32_i32_15(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppArray_i32_i32_Il2CppString16(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString7(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Exception_IXmlLineInfo10(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>);
            ctor fn New_Il2CppString_Il2CppString_IXmlLineInfo9(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString8(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_i32_i32_13(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppString_i32_i32_Il2CppString14(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString2(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_i32_i32_Il2CppString5(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray6(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Exception_i32_i32_17(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Exception_i32_i32_Il2CppString18(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_IXmlLineInfo11(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_IXmlLineInfo_Il2CppString12(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_i32_15(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_i32_Il2CppString16(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString7(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception_IXmlLineInfo10(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_IXmlLineInfo9(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString8(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_i32_i32_13(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_i32_i32_Il2CppString14(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, sourceUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
