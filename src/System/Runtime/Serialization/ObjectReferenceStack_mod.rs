use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectReferenceStack")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectReferenceStack", feature = "System+Runtime+Serialization+ObjectReferenceStack")]
    struct ObjectReferenceStack {
        fields {
            pub count: i32,
            pub objectArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub isReferenceArray: __il::Gc<__il::Il2CppArray<bool>>,
            pub objectDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Contains(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn EnsureSetAsIsReference(obj: __il::Gc<__il::Il2CppObject>);
            inst fn Pop(obj: __il::Gc<__il::Il2CppObject>);
            inst fn Push(obj: __il::Gc<__il::Il2CppObject>);
            inst fn get_Count() -> i32;
        }
    }
}
