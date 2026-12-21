use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+TreeSet_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "TreeSet`1", feature = "System+Collections+Generic+TreeSet_1")]
    class TreeSet_1<T>: crate::System::Collections::Generic::SortedSet_1<T> {
        methods {
            virtual(35) fn AddIfNotPresent(item: T) -> bool;
            ctor fn New_0();
            ctor fn New_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>);
            ctor fn New_SerializationInfo_StreamingContext2(siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
