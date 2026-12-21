use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+WeakReference")]
cordl_type! {
    #[il2cpp("System", "WeakReference", feature = "System+WeakReference")]
    class WeakReference: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub isLongReference: bool,
            pub gcHandle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn AllocateHandle(target: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn Finalize();
            virtual(9) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppObject1(target: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject__cordl_bool2(target: __il::Gc<__il::Il2CppObject>, trackResurrection: bool);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject1(target: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject__cordl_bool2(target: __il::Gc<__il::Il2CppObject>, trackResurrection: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_IsAlive() -> bool;
            virtual(6) fn get_Target() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn get_TrackResurrection() -> bool;
            virtual(7) fn set_Target(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
