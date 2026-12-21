use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShuffleExtensions")]
cordl_type! {
    #[il2cpp("", "ShuffleExtensions", feature = "ShuffleExtensions")]
    class ShuffleExtensions: __il::Il2CppObject {
        methods {
            static fn PickRandomElementsWithTombstone<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, limit: i32, count: i32, random: __il::Gc<crate::System::Random>, tombstone: T) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            static fn Shuffle<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, random: __il::Gc<crate::System::Random>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            static fn ShuffleInPlace<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, random: __il::Gc<crate::System::Random>);
            static fn TakeWithTombstone<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, limit: i32, tombstone: T) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            static fn ZipSkipTombstone(collection1: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, collection2: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, collection2Tombstone: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::ValueTuple_2<i32, i32>>>;
        }
    }
}
