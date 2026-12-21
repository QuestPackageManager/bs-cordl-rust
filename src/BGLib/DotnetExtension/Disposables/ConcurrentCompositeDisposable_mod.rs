use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Disposables+ConcurrentCompositeDisposable")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Disposables", "ConcurrentCompositeDisposable", feature = "BGLib+DotnetExtension+Disposables+ConcurrentCompositeDisposable")]
    class ConcurrentCompositeDisposable: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::IDisposable>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::IDisposable>>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub _gate: __il::Gc<__il::Il2CppObject>,
            pub _disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::System::IDisposable>);
            inst fn Clear();
            inst fn Contains(item: __il::Gc<crate::System::IDisposable>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>, arrayIndex: i32);
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::IDisposable>>>;
            ctor fn New_0();
            ctor fn New_IEnumerable_1_3(checkers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::IDisposable>>>);
            ctor fn New_Il2CppArray2(checkers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>);
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(item: __il::Gc<crate::System::IDisposable>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable_1_3(checkers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::IDisposable>>>) = ".ctor";
            inst fn _ctor_Il2CppArray2(checkers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
