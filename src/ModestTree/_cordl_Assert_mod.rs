use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Assert")]
cordl_type! {
    #[il2cpp("ModestTree", "Assert", feature = "ModestTree+Assert")]
    class _cordl_Assert: __il::Il2CppObject {
        methods {
            static fn CreateException_0() -> __il::Gc<crate::Zenject::ZenjectException> = "CreateException";
            static fn CreateException_Exception_Il2CppString_Il2CppArray3(innerException: __il::Gc<crate::System::Exception>, message: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::ZenjectException> = "CreateException";
            static fn CreateException_Il2CppString1(message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ZenjectException> = "CreateException";
            static fn CreateException_Il2CppString_Il2CppArray2(message: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::ZenjectException> = "CreateException";
            static fn DerivesFromOrEqual_Type0<T>(_cordl_type: __il::Gc<crate::System::Type>) = "DerivesFromOrEqual";
            static fn DerivesFromOrEqual_Type1(childType: __il::Gc<crate::System::Type>, parentType: __il::Gc<crate::System::Type>) = "DerivesFromOrEqual";
            static fn DerivesFrom_Type0<T>(_cordl_type: __il::Gc<crate::System::Type>) = "DerivesFrom";
            static fn DerivesFrom_Type1(childType: __il::Gc<crate::System::Type>, parentType: __il::Gc<crate::System::Type>) = "DerivesFrom";
            static fn IsApproximately(left: f32, right: f32, epsilon: f32);
            static fn IsEmpty_IEnumerable_1_1<T>(sequence: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = "IsEmpty";
            static fn IsEmpty_IList_1_0<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>) = "IsEmpty";
            static fn IsEqual_Func_1_1(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>, messageGenerator: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>) = "IsEqual";
            static fn IsEqual_Il2CppObject_Il2CppObject0(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>) = "IsEqual";
            static fn IsEqual_Il2CppString2(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = "IsEqual";
            static fn IsNotEmpty_IEnumerable_1_Il2CppString1<T>(val: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, message: __il::Gc<__il::Il2CppString>) = "IsNotEmpty";
            static fn IsNotEmpty_Il2CppString0(str: __il::Gc<__il::Il2CppString>) = "IsNotEmpty";
            static fn IsNotEqual_Func_1_1(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>, messageGenerator: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>) = "IsNotEqual";
            static fn IsNotEqual_Il2CppObject_Il2CppObject0(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>) = "IsNotEqual";
            static fn IsNotEqual_Il2CppString2(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = "IsNotEqual";
            static fn IsNotNull_Il2CppObject0(val: __il::Gc<__il::Il2CppObject>) = "IsNotNull";
            static fn IsNotNull_Il2CppString1(val: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = "IsNotNull";
            static fn IsNotNull_Il2CppString_Il2CppObject2(val: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>) = "IsNotNull";
            static fn IsNotNull_Il2CppString_Il2CppObject_Il2CppObject3(val: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>, p2: __il::Gc<__il::Il2CppObject>) = "IsNotNull";
            static fn IsNull_Il2CppObject0(val: __il::Gc<__il::Il2CppObject>) = "IsNull";
            static fn IsNull_Il2CppString1(val: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = "IsNull";
            static fn IsNull_Il2CppString_Il2CppObject2(val: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>) = "IsNull";
            static fn IsType_Il2CppObject0<T>(obj: __il::Gc<__il::Il2CppObject>) = "IsType";
            static fn IsType_Il2CppString1<T>(obj: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = "IsType";
            static fn That_Il2CppString1(condition: bool, message: __il::Gc<__il::Il2CppString>) = "That";
            static fn That_Il2CppString_Il2CppObject2(condition: bool, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>) = "That";
            static fn That_Il2CppString_Il2CppObject_Il2CppObject3(condition: bool, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>, p2: __il::Gc<__il::Il2CppObject>) = "That";
            static fn That_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject4(condition: bool, message: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>, p2: __il::Gc<__il::Il2CppObject>, p3: __il::Gc<__il::Il2CppObject>) = "That";
            static fn That__cordl_bool0(condition: bool) = "That";
            static fn Throws_Action0(action: __il::Gc<crate::System::Action>) = "Throws";
            static fn Throws_Action1<TException>(action: __il::Gc<crate::System::Action>) = "Throws";
            static fn Warn_Func_1_1(condition: bool, messageGenerator: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>) = "Warn";
            static fn Warn_Il2CppString2(condition: bool, message: __il::Gc<__il::Il2CppString>) = "Warn";
            static fn Warn__cordl_bool0(condition: bool) = "Warn";
        }
    }
}
