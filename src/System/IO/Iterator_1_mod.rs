use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Iterator_1")]
cordl_type! {
    #[il2cpp("System.IO", "Iterator`1", feature = "System+IO+Iterator_1")]
    class Iterator_1<TSource>: __il::Il2CppObject, contract = Iterator_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TSource>,
            crate::System::Collections::Generic::IEnumerator_1<TSource>,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _threadId: i32,
            pub state: i32,
            pub current: TSource,
        }
        methods {
            abstract(11) fn Clone() -> __il::Gc<crate::System::IO::Iterator_1<TSource>>;
            inst fn Dispose_0() = "Dispose";
            virtual(12) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TSource>>;
            abstract(13) fn MoveNext() -> bool;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> TSource;
        }
    }
}
