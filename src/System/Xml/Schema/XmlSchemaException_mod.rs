use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaException")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaException", feature = "System+Xml+Schema+XmlSchemaException")]
    class XmlSchemaException: crate::System::SystemException {
        fields {
            pub res: __il::Gc<__il::Il2CppString>,
            pub args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub sourceUri: __il::Gc<__il::Il2CppString>,
            pub lineNumber: i32,
            pub linePosition: i32,
            pub sourceSchemaObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateMessage(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_1();
            ctor fn New_Il2CppString2(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppArray5(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_Il2CppString_Il2CppArray_Exception_Il2CppString_i32_i32_XmlSchemaObject13(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New_Il2CppString_Il2CppArray_Il2CppString_i32_i32_9(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppArray_XmlSchemaObject12(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New_Il2CppString_Il2CppString6(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_i32_i32_7(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_Il2CppString_XmlSchemaObject11(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New_Il2CppString_Il2CppString_i32_i32_8(res: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_Il2CppString_XmlSchemaObject10(res: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetSchemaObject(source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn SetSource_Il2CppString_i32_i32_0(sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = "SetSource";
            inst fn SetSource_XmlSchemaObject1(source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "SetSource";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString2(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray5(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Exception_Il2CppString_i32_i32_XmlSchemaObject13(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Il2CppString_i32_i32_9(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_XmlSchemaObject12(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString6(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_i32_i32_7(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_XmlSchemaObject11(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_i32_i32_8(res: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_Il2CppString_XmlSchemaObject10(res: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_GetRes() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SourceSchemaObject() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            inst fn get_SourceUri() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
