use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+AsyncUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "AsyncUtils", feature = "Newtonsoft+Json+Utilities+AsyncUtils")]
    class AsyncUtils: __il::Il2CppObject {
        methods {
            static fn CancelIfRequestedAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CancelIfRequestedAsync";
            static fn CancelIfRequestedAsync_CancellationToken1<T>(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "CancelIfRequestedAsync";
            static fn FromCanceled_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FromCanceled";
            static fn FromCanceled_CancellationToken1<T>(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "FromCanceled";
            static fn IsCompletedSuccessfully(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> bool;
            static fn ReadAsync(reader: __il::Gc<crate::System::IO::TextReader>, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            static fn ToAsync(value: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn WriteAsync_Il2CppArray_i32_i32_CancellationToken2(writer: __il::Gc<crate::System::IO::TextWriter>, value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            static fn WriteAsync_Il2CppChar_CancellationToken0(writer: __il::Gc<crate::System::IO::TextWriter>, value: __il::Il2CppChar, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            static fn WriteAsync_Il2CppString_CancellationToken1(writer: __il::Gc<crate::System::IO::TextWriter>, value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
        }
    }
}
