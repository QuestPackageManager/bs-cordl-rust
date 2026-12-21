use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AggregateException")]
cordl_type! {
    #[il2cpp("System", "AggregateException", feature = "System+AggregateException")]
    class AggregateException: crate::System::Exception {
        fields {
            pub m_innerExceptions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Exception>>>,
        }
        methods {
            inst fn Flatten() -> __il::Gc<crate::System::AggregateException>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_IEnumerable_1_1(innerExceptions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Exception>>>);
            ctor fn New_IEnumerable_1_6(innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>);
            ctor fn New_Il2CppArray2(innerExceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>);
            ctor fn New_Il2CppString_IEnumerable_1_3(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Exception>>>);
            ctor fn New_Il2CppString_IEnumerable_1_7(message: __il::Gc<__il::Il2CppString>, innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>);
            ctor fn New_Il2CppString_IList_1_5(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Exception>>>);
            ctor fn New_Il2CppString_IList_1_8(message: __il::Gc<__il::Il2CppString>, innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>);
            ctor fn New_Il2CppString_Il2CppArray4(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>);
            ctor fn New_SerializationInfo_StreamingContext9(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable_1_1(innerExceptions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_6(innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>) = ".ctor";
            inst fn _ctor_Il2CppArray2(innerExceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_Il2CppString_IEnumerable_1_3(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_Il2CppString_IEnumerable_1_7(message: __il::Gc<__il::Il2CppString>, innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>) = ".ctor";
            inst fn _ctor_Il2CppString_IList_1_5(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_Il2CppString_IList_1_8(message: __il::Gc<__il::Il2CppString>, innerExceptionInfos: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray4(message: __il::Gc<__il::Il2CppString>, innerExceptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Exception>>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext9(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_InnerExceptions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Exception>>>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
