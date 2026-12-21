use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskCanceledException")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskCanceledException", feature = "System+Threading+Tasks+TaskCanceledException")]
    class TaskCanceledException: crate::System::OperationCanceledException {
        fields {
            pub _canceledTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Task2(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Task2(task: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
        }
    }
}
