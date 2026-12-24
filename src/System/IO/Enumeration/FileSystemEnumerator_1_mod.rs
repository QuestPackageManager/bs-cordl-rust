use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerator_1")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerator`1", feature = "System+IO+Enumeration+FileSystemEnumerator_1")]
    class FileSystemEnumerator_1<TResult>: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject, contract = FileSystemEnumerator_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TResult>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _originalRootDirectory: __il::Gc<__il::Il2CppString>,
            pub _rootDirectory: __il::Gc<__il::Il2CppString>,
            pub _options: __il::Gc<crate::System::IO::EnumerationOptions>,
            pub _lock: __il::Gc<__il::Il2CppObject>,
            pub _currentPath: __il::Gc<__il::Il2CppString>,
            pub _directoryHandle: crate::System::IntPtr,
            pub _lastEntryFound: bool,
            pub _pending: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<__il::Il2CppString>>>,
            pub _entry: crate::GlobalNamespace::Interop_Sys_DirectoryEntry,
            pub _current: TResult,
            pub _pathBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _entryBuffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CloseDirectoryHandle();
            virtual(13) fn ContinueOnError(error: i32) -> bool;
            inst fn CreateDirectoryHandle(path: __il::Gc<__il::Il2CppString>, ignoreNotFound: bool) -> crate::System::IntPtr;
            inst fn DequeueNextDirectory() -> bool;
            inst fn DirectoryFinished();
            inst fn Dispose_0() = "Dispose";
            virtual(14) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn FindNextEntry_0() = "FindNextEntry";
            inst fn FindNextEntry_Il2CppObject_i32_1(entryBufferPtr: __il::Gc<__il::Il2CppObject>, bufferLength: i32) = "FindNextEntry";
            inst fn InternalContinueOnError(info: crate::GlobalNamespace::Interop_ErrorInfo, ignoreNotFound: bool) -> bool;
            inst fn InternalDispose(disposing: bool);
            static fn IsAccessError(info: crate::GlobalNamespace::Interop_ErrorInfo) -> bool;
            static fn IsDirectoryNotFound(info: crate::GlobalNamespace::Interop_ErrorInfo) -> bool;
            inst fn MoveNext() -> bool;
            ctor fn New(directory: __il::Gc<__il::Il2CppString>, options: __il::Gc<crate::System::IO::EnumerationOptions>);
            virtual(12) fn OnDirectoryFinished(directory: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn Reset();
            virtual(9) fn ShouldIncludeEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> bool;
            virtual(10) fn ShouldRecurseIntoEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> bool;
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            abstract(11) fn TransformEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> TResult;
            inst fn _ctor(directory: __il::Gc<__il::Il2CppString>, options: __il::Gc<crate::System::IO::EnumerationOptions>) = ".ctor";
            inst fn get_Current() -> TResult;
        }
    }
}
