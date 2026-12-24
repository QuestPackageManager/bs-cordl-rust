use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Object")]
cordl_type! {
    #[il2cpp("UnityEngine", "Object", feature = "UnityEngine+Object")]
    class Object: __il::Il2CppObject, marker = UnityObject {
        fields {
            pub m_CachedPtr: crate::System::IntPtr,
        }
        consts {
            cloneDestroyedMessage: &'static str = "Instantiate failed because the clone was destroyed during creation. This can happen if DestroyImmediate is called in MonoBehaviour.Awake.";
            kInstanceID_None: i32 = 0i32;
            objectIsNullMessage: &'static str = "The Object you want to instantiate is null.";
        }
        types {
            #[cfg(feature = "UnityEngine+Object+MarshalledUnityObject")]
            pub MarshalledUnityObject = crate::UnityEngine::Object_MarshalledUnityObject;
        }
        methods {
            static fn CheckNullArgument(arg: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>);
            static fn CompareBaseObjects(lhs: __il::Gc<crate::UnityEngine::Object>, rhs: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn CurrentThreadIsMainThread() -> bool;
            static fn DestroyImmediate_Injected(obj: crate::System::IntPtr, allowDestroyingAssets: bool);
            static fn DestroyImmediate_Object1(obj: __il::Gc<crate::UnityEngine::Object>) = "DestroyImmediate";
            static fn DestroyImmediate__cordl_bool0(obj: __il::Gc<crate::UnityEngine::Object>, allowDestroyingAssets: bool) = "DestroyImmediate";
            static fn DestroyObject_Object1(obj: __il::Gc<crate::UnityEngine::Object>) = "DestroyObject";
            static fn DestroyObject_f32_0(obj: __il::Gc<crate::UnityEngine::Object>, t: f32) = "DestroyObject";
            static fn Destroy_Injected(obj: crate::System::IntPtr, t: f32);
            static fn Destroy_Object1(obj: __il::Gc<crate::UnityEngine::Object>) = "Destroy";
            static fn Destroy_f32_0(obj: __il::Gc<crate::UnityEngine::Object>, t: f32) = "Destroy";
            static fn DoesObjectWithInstanceIDExist(instanceID: crate::UnityEngine::EntityId) -> bool;
            static fn DoesObjectWithInstanceIDExist_Injected(instanceID: __il::ByRef<crate::UnityEngine::EntityId>) -> bool;
            static fn DontDestroyOnLoad(target: __il::Gc<crate::UnityEngine::Object>);
            static fn DontDestroyOnLoad_Injected(target: crate::System::IntPtr);
            inst fn EnsureRunningOnMainThread();
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn FindAnyObjectByType_0<T>() -> T = "FindAnyObjectByType";
            static fn FindAnyObjectByType_FindObjectsInactive1<T>(findObjectsInactive: crate::UnityEngine::FindObjectsInactive) -> T = "FindAnyObjectByType";
            static fn FindAnyObjectByType_Type2(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "FindAnyObjectByType";
            static fn FindAnyObjectByType_Type_FindObjectsInactive3(_cordl_type: __il::Gc<crate::System::Type>, findObjectsInactive: crate::UnityEngine::FindObjectsInactive) -> __il::Gc<crate::UnityEngine::Object> = "FindAnyObjectByType";
            static fn FindFirstObjectByType_0<T>() -> T = "FindFirstObjectByType";
            static fn FindFirstObjectByType_FindObjectsInactive1<T>(findObjectsInactive: crate::UnityEngine::FindObjectsInactive) -> T = "FindFirstObjectByType";
            static fn FindFirstObjectByType_Type2(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "FindFirstObjectByType";
            static fn FindFirstObjectByType_Type_FindObjectsInactive3(_cordl_type: __il::Gc<crate::System::Type>, findObjectsInactive: crate::UnityEngine::FindObjectsInactive) -> __il::Gc<crate::UnityEngine::Object> = "FindFirstObjectByType";
            static fn FindObjectFromInstanceID(instanceID: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Object>;
            static fn FindObjectFromInstanceIDThreadSafe(instanceID: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Object>;
            static fn FindObjectFromInstanceIDThreadSafe_Injected(instanceID: __il::ByRef<crate::UnityEngine::EntityId>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn FindObjectFromInstanceID_Injected(instanceID: __il::ByRef<crate::UnityEngine::EntityId>) -> crate::System::IntPtr;
            static fn FindObjectOfType_0<T>() -> T = "FindObjectOfType";
            static fn FindObjectOfType_Type2(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "FindObjectOfType";
            static fn FindObjectOfType_Type__cordl_bool3(_cordl_type: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<crate::UnityEngine::Object> = "FindObjectOfType";
            static fn FindObjectOfType__cordl_bool1<T>(includeInactive: bool) -> T = "FindObjectOfType";
            static fn FindObjectsByType_FindObjectsInactive_FindObjectsSortMode3<T>(findObjectsInactive: crate::UnityEngine::FindObjectsInactive, sortMode: crate::UnityEngine::FindObjectsSortMode) -> __il::Gc<__il::Il2CppArray<T>> = "FindObjectsByType";
            static fn FindObjectsByType_FindObjectsSortMode2<T>(sortMode: crate::UnityEngine::FindObjectsSortMode) -> __il::Gc<__il::Il2CppArray<T>> = "FindObjectsByType";
            static fn FindObjectsByType_Type_FindObjectsInactive_FindObjectsSortMode1(_cordl_type: __il::Gc<crate::System::Type>, findObjectsInactive: crate::UnityEngine::FindObjectsInactive, sortMode: crate::UnityEngine::FindObjectsSortMode) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "FindObjectsByType";
            static fn FindObjectsByType_Type_FindObjectsSortMode0(_cordl_type: __il::Gc<crate::System::Type>, sortMode: crate::UnityEngine::FindObjectsSortMode) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "FindObjectsByType";
            static fn FindObjectsOfTypeAll(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn FindObjectsOfTypeIncludingAssets(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn FindObjectsOfType_2<T>() -> __il::Gc<__il::Il2CppArray<T>> = "FindObjectsOfType";
            static fn FindObjectsOfType_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "FindObjectsOfType";
            static fn FindObjectsOfType_Type__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "FindObjectsOfType";
            static fn FindObjectsOfType__cordl_bool3<T>(includeInactive: bool) -> __il::Gc<__il::Il2CppArray<T>> = "FindObjectsOfType";
            static fn FindSceneObjectsOfType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn ForceLoadFromInstanceID(instanceID: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Object>;
            static fn ForceLoadFromInstanceID_Injected(instanceID: __il::ByRef<crate::UnityEngine::EntityId>) -> crate::System::IntPtr;
            inst fn GetCachedPtr() -> crate::System::IntPtr;
            inst fn GetEntityId() -> crate::UnityEngine::EntityId;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetInstanceID() -> i32;
            inst fn GetName() -> __il::Gc<__il::Il2CppString>;
            static fn GetName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetOffsetOfInstanceIDInCPlusPlusObject() -> i32;
            static fn GetPtrFromInstanceID(instanceID: crate::UnityEngine::EntityId, objectType: __il::Gc<crate::System::Type>, isMonoBehaviour: __il::ByRefMut<bool>) -> crate::System::IntPtr;
            static fn GetPtrFromInstanceID_Injected(instanceID: __il::ByRef<crate::UnityEngine::EntityId>, objectType: __il::Gc<crate::System::Type>, isMonoBehaviour: __il::ByRefMut<bool>) -> crate::System::IntPtr;
            static fn InstantiateAsync_InstantiateParameters_CancellationToken12<T>(original: T, parameters: crate::UnityEngine::InstantiateParameters, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_T0<T>(original: T) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_Transform1<T>(original: T, parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_Transform_Vector3_Quaternion3<T>(original: T, parent: __il::Gc<crate::UnityEngine::Transform>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_Vector3_Quaternion2<T>(original: T, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_Vector3_Quaternion_InstantiateParameters_CancellationToken14<T>(original: T, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parameters: crate::UnityEngine::InstantiateParameters, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_4<T>(original: T, count: i32) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_InstantiateParameters_CancellationToken13<T>(original: T, count: i32, parameters: crate::UnityEngine::InstantiateParameters, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_ReadOnlySpan_1_ReadOnlySpan_1_7<T>(original: T, count: i32, positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, rotations: crate::System::ReadOnlySpan_1<crate::UnityEngine::Quaternion>) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_ReadOnlySpan_1_ReadOnlySpan_1_InstantiateParameters_CancellationToken16<T>(original: T, count: i32, positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, rotations: crate::System::ReadOnlySpan_1<crate::UnityEngine::Quaternion>, parameters: crate::UnityEngine::InstantiateParameters, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Transform5<T>(original: T, count: i32, parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Transform_ReadOnlySpan_1_ReadOnlySpan_1_10<T>(original: T, count: i32, parent: __il::Gc<crate::UnityEngine::Transform>, positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, rotations: crate::System::ReadOnlySpan_1<crate::UnityEngine::Quaternion>) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Transform_ReadOnlySpan_1_ReadOnlySpan_1_CancellationToken11<T>(original: T, count: i32, parent: __il::Gc<crate::UnityEngine::Transform>, positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, rotations: crate::System::ReadOnlySpan_1<crate::UnityEngine::Quaternion>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Transform_Vector3_Quaternion8<T>(original: T, count: i32, parent: __il::Gc<crate::UnityEngine::Transform>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Transform_Vector3_Quaternion_CancellationToken9<T>(original: T, count: i32, parent: __il::Gc<crate::UnityEngine::Transform>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Vector3_Quaternion6<T>(original: T, count: i32, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn InstantiateAsync_i32_Vector3_Quaternion_InstantiateParameters_CancellationToken15<T>(original: T, count: i32, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parameters: crate::UnityEngine::InstantiateParameters, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::UnityEngine::AsyncInstantiateOperation_1<T>> = "InstantiateAsync";
            static fn Instantiate_Object2(original: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_Object_Scene3(original: __il::Gc<crate::UnityEngine::Object>, scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_Object_Transform6(original: __il::Gc<crate::UnityEngine::Object>, parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_Object_Transform__cordl_bool7(original: __il::Gc<crate::UnityEngine::Object>, parent: __il::Gc<crate::UnityEngine::Transform>, instantiateInWorldSpace: bool) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_Object_Vector3_Quaternion0(original: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_Object_Vector3_Quaternion_Transform1(original: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Object> = "Instantiate";
            static fn Instantiate_T8<T>(original: T) -> T = "Instantiate";
            static fn Instantiate_T_InstantiateParameters4<T>(original: T, parameters: crate::UnityEngine::InstantiateParameters) -> T = "Instantiate";
            static fn Instantiate_T_Transform11<T>(original: T, parent: __il::Gc<crate::UnityEngine::Transform>) -> T = "Instantiate";
            static fn Instantiate_T_Transform__cordl_bool12<T>(original: T, parent: __il::Gc<crate::UnityEngine::Transform>, worldPositionStays: bool) -> T = "Instantiate";
            static fn Instantiate_T_Vector3_Quaternion9<T>(original: T, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> T = "Instantiate";
            static fn Instantiate_T_Vector3_Quaternion_InstantiateParameters5<T>(original: T, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parameters: crate::UnityEngine::InstantiateParameters) -> T = "Instantiate";
            static fn Instantiate_T_Vector3_Quaternion_Transform10<T>(original: T, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>) -> T = "Instantiate";
            static fn Internal_CloneSingle(data: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_CloneSingleWithParams(data: __il::Gc<crate::UnityEngine::Object>, parameters: crate::UnityEngine::InstantiateParameters) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_CloneSingleWithParams_Injected(data: crate::System::IntPtr, parameters: __il::ByRef<crate::UnityEngine::InstantiateParameters>) -> crate::System::IntPtr;
            static fn Internal_CloneSingleWithParent(data: __il::Gc<crate::UnityEngine::Object>, parent: __il::Gc<crate::UnityEngine::Transform>, worldPositionStays: bool) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_CloneSingleWithParent_Injected(data: crate::System::IntPtr, parent: crate::System::IntPtr, worldPositionStays: bool) -> crate::System::IntPtr;
            static fn Internal_CloneSingleWithScene(data: __il::Gc<crate::UnityEngine::Object>, scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_CloneSingleWithScene_Injected(data: crate::System::IntPtr, scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>) -> crate::System::IntPtr;
            static fn Internal_CloneSingle_Injected(data: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Internal_InstantiateAsyncWithParams(original: __il::Gc<crate::UnityEngine::Object>, count: i32, parameters: crate::UnityEngine::InstantiateParameters, positions: crate::System::IntPtr, positionsCount: i32, rotations: crate::System::IntPtr, rotationsCount: i32) -> crate::System::IntPtr;
            static fn Internal_InstantiateAsyncWithParams_Injected(original: crate::System::IntPtr, count: i32, parameters: __il::ByRef<crate::UnityEngine::InstantiateParameters>, positions: crate::System::IntPtr, positionsCount: i32, rotations: crate::System::IntPtr, rotationsCount: i32) -> crate::System::IntPtr;
            static fn Internal_InstantiateSingle(data: __il::Gc<crate::UnityEngine::Object>, pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_InstantiateSingleWithParams(data: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parameters: crate::UnityEngine::InstantiateParameters) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_InstantiateSingleWithParams_Injected(data: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, rotation: __il::ByRef<crate::UnityEngine::Quaternion>, parameters: __il::ByRef<crate::UnityEngine::InstantiateParameters>) -> crate::System::IntPtr;
            static fn Internal_InstantiateSingleWithParent(data: __il::Gc<crate::UnityEngine::Object>, parent: __il::Gc<crate::UnityEngine::Transform>, pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> __il::Gc<crate::UnityEngine::Object>;
            static fn Internal_InstantiateSingleWithParent_Injected(data: crate::System::IntPtr, parent: crate::System::IntPtr, pos: __il::ByRef<crate::UnityEngine::Vector3>, rot: __il::ByRef<crate::UnityEngine::Quaternion>) -> crate::System::IntPtr;
            static fn Internal_InstantiateSingle_Injected(data: crate::System::IntPtr, pos: __il::ByRef<crate::UnityEngine::Vector3>, rot: __il::ByRef<crate::UnityEngine::Quaternion>) -> crate::System::IntPtr;
            static fn IsNativeObjectAlive(o: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn IsPersistent(obj: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn IsPersistent_Injected(obj: crate::System::IntPtr) -> bool;
            inst fn MarkDirty();
            static fn MarkDirty_Injected(_unity_self: crate::System::IntPtr);
            ctor fn New();
            inst fn SetName(name: __il::Gc<__il::Il2CppString>);
            static fn SetName_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Injected(obj: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn ToString_Object1(obj: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor() = ".ctor";
            inst fn get_hideFlags() -> crate::UnityEngine::HideFlags;
            static fn get_hideFlags_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::HideFlags;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(x: __il::Gc<crate::UnityEngine::Object>, y: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn op_Implicit(exists: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn op_Inequality(x: __il::Gc<crate::UnityEngine::Object>, y: __il::Gc<crate::UnityEngine::Object>) -> bool;
            inst fn set_hideFlags(value: crate::UnityEngine::HideFlags);
            static fn set_hideFlags_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::HideFlags);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Object+MarshalledUnityObject")]
cordl_type! {
    #[il2cpp("UnityEngine", "Object/MarshalledUnityObject", feature = "UnityEngine+Object+MarshalledUnityObject")]
    class Object_MarshalledUnityObject: __il::Il2CppObject {
        methods {
            static fn Marshal<T>(obj: T) -> crate::System::IntPtr;
            static fn MarshalNotNull<T>(obj: T) -> crate::System::IntPtr;
            static fn TryThrowEditorNullExceptionObject(unityObj: __il::Gc<crate::UnityEngine::Object>, paramterName: __il::Gc<__il::Il2CppString>);
        }
    }
}
