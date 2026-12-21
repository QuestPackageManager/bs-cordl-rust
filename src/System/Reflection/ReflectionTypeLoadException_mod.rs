use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ReflectionTypeLoadException")]
cordl_type! {
    #[il2cpp("System.Reflection", "ReflectionTypeLoadException", feature = "System+Reflection+ReflectionTypeLoadException")]
    class ReflectionTypeLoadException: crate::System::SystemException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _Types_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _LoaderExceptions_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>,
        }
        methods {
            inst fn CreateString(isMessage: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Il2CppArray_Il2CppArray0(classes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, exceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray_Il2CppArray0(classes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, exceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_LoaderExceptions() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Types() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
