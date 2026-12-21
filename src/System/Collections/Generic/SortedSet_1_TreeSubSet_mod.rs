use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedSet_1+TreeSubSet")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedSet`1/TreeSubSet", feature = "System+Collections+Generic+SortedSet_1+TreeSubSet")]
    class SortedSet_1_TreeSubSet<T>: crate::System::Collections::Generic::SortedSet_1<T> {
        implements {
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _underlying: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>,
            pub _min: T,
            pub _max: T,
            pub _lBoundActive: bool,
            pub _uBoundActive: bool,
        }
        methods {
            virtual(35) fn AddIfNotPresent(item: T) -> bool;
            virtual(32) fn BreadthFirstTreeWalk(action: __il::Gc<crate::System::Collections::Generic::TreeWalkPredicate_1<T>>) -> bool;
            virtual(37) fn Clear();
            virtual(38) fn Contains(item: T) -> bool;
            virtual(36) fn DoRemove(item: T) -> bool;
            virtual(39) fn FindNode(item: T) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            virtual(46) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(45) fn GetViewBetween(lowerValue: T, upperValue: T) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>;
            virtual(31) fn InOrderTreeWalk(action: __il::Gc<crate::System::Collections::Generic::TreeWalkPredicate_1<T>>) -> bool;
            virtual(40) fn InternalIndexOf(item: T) -> i32;
            virtual(34) fn IsWithinRange(item: T) -> bool;
            ctor fn New(Underlying: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>, Min: T, Max: T, lowerBoundActive: bool, upperBoundActive: bool);
            virtual(47) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            virtual(33) fn VersionCheck();
            inst fn VersionCheckImpl();
            inst fn _VersionCheckImpl_b__20_0(n: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> bool = "<VersionCheckImpl>b__20_0";
            inst fn _ctor(Underlying: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>, Min: T, Max: T, lowerBoundActive: bool, upperBoundActive: bool) = ".ctor";
            virtual(44) fn get_MaxInternal() -> T;
            virtual(43) fn get_MinInternal() -> T;
        }
    }
}
