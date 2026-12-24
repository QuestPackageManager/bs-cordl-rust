use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerable`1", feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
    class FileSystemEnumerable_1<TResult>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TResult>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _enumerator: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>>,
            pub _transform: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>>,
            pub _options: __il::Gc<crate::System::IO::EnumerationOptions>,
            pub _directory: __il::Gc<__il::Il2CppString>,
            pub _ShouldIncludePredicate_k__BackingField: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>>,
            pub _ShouldRecursePredicate_k__BackingField: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>>,
        }
        types {
            #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
            pub DelegateEnumerator = crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>;
            #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
            pub FindPredicate = crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>;
            #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
            pub FindTransform = crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TResult>>;
            ctor fn New(directory: __il::Gc<__il::Il2CppString>, transform: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>>, options: __il::Gc<crate::System::IO::EnumerationOptions>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(directory: __il::Gc<__il::Il2CppString>, transform: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>>, options: __il::Gc<crate::System::IO::EnumerationOptions>) = ".ctor";
            inst fn get_ShouldIncludePredicate() -> __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>>;
            inst fn get_ShouldRecursePredicate() -> __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>>;
            inst fn set_ShouldIncludePredicate(value: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>>);
        }
    }
}
// The parent, `crate::System::IO::Enumeration::FileSystemEnumerator_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerable`1/DelegateEnumerator", feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
    class FileSystemEnumerable_1_DelegateEnumerator<TResult>: crate::System::IO::Enumeration::FileSystemEnumerator_1<TResult>, parent_fields = 0x10 {
        __cordl_parent__originalRootDirectory: __il::Gc<__il::Il2CppString>,
        __cordl_parent__rootDirectory: __il::Gc<__il::Il2CppString>,
        __cordl_parent__options: __il::Gc<crate::System::IO::EnumerationOptions>,
        __cordl_parent__lock: __il::Gc<__il::Il2CppObject>,
        __cordl_parent__currentPath: __il::Gc<__il::Il2CppString>,
        __cordl_parent__directoryHandle: crate::System::IntPtr,
        __cordl_parent__lastEntryFound: bool,
        __cordl_parent__pending: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<__il::Il2CppString>>>,
        __cordl_parent__entry: crate::GlobalNamespace::Interop_Sys_DirectoryEntry,
        __cordl_parent__current: TResult,
        __cordl_parent__pathBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        __cordl_parent__entryBuffer: __il::Gc<__il::Il2CppArray<u8>>,
    } {
        fields {
            pub _enumerable: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>>,
        }
        methods {
            ctor fn New(enumerable: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>>);
            virtual(9) fn ShouldIncludeEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> bool;
            virtual(10) fn ShouldRecurseIntoEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> bool;
            virtual(11) fn TransformEntry(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> TResult;
            inst fn _ctor(enumerable: __il::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerable`1/FindPredicate", feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
    class FileSystemEnumerable_1_FindPredicate<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEnumerable`1/FindTransform", feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
    class FileSystemEnumerable_1_FindTransform<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
