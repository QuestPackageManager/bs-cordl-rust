use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+WeakReference_1")]
cordl_type! {
    #[il2cpp("System", "WeakReference`1", feature = "System+WeakReference_1")]
    class WeakReference_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub handle: crate::System::Runtime::InteropServices::GCHandle,
            pub trackResurrection: bool,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_T0(target: T);
            ctor fn New_T__cordl_bool1(target: T, trackResurrection: bool);
            inst fn SetTarget(target: T);
            inst fn TryGetTarget(target: __il::ByRefMut<T>) -> bool;
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_T0(target: T) = ".ctor";
            inst fn _ctor_T__cordl_bool1(target: T, trackResurrection: bool) = ".ctor";
        }
    }
}
