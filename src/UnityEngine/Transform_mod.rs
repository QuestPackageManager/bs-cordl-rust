use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Transform")]
cordl_type! {
    #[il2cpp("UnityEngine", "Transform", feature = "UnityEngine+Transform")]
    class Transform: crate::UnityEngine::Component, marker = UnityObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        types {
            #[cfg(feature = "UnityEngine+Transform+Enumerator")]
            pub Enumerator = crate::UnityEngine::Transform_Enumerator;
        }
        methods {
            inst fn DetachChildren();
            static fn DetachChildren_Injected(_unity_self: crate::System::IntPtr);
            inst fn Find(n: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn FindChild(n: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn FindRelativeTransformWithPath(path: __il::Gc<__il::Il2CppString>, isActiveOnly: bool) -> __il::Gc<crate::UnityEngine::Transform>;
            static fn FindRelativeTransformWithPath_Injected(_unity_self: crate::System::IntPtr, path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, isActiveOnly: bool) -> crate::System::IntPtr;
            inst fn GetChild(index: i32) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn GetChildCount() -> i32;
            static fn GetChildCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn GetChild_Injected(_unity_self: crate::System::IntPtr, index: i32) -> crate::System::IntPtr;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetLocalEulerAngles(order: crate::UnityEngine::RotationOrder) -> crate::UnityEngine::Vector3;
            static fn GetLocalEulerAngles_Injected(_unity_self: crate::System::IntPtr, order: crate::UnityEngine::RotationOrder, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetLocalPositionAndRotation(localPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, localRotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn GetLocalPositionAndRotation_Injected(_unity_self: crate::System::IntPtr, localPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, localRotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn GetParent() -> __il::Gc<crate::UnityEngine::Transform>;
            static fn GetParent_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetPositionAndRotation(position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn GetPositionAndRotation_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn GetRoot() -> __il::Gc<crate::UnityEngine::Transform>;
            static fn GetRoot_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetRotationOrderInternal() -> i32;
            static fn GetRotationOrderInternal_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetSiblingIndex() -> i32;
            static fn GetSiblingIndex_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn Internal_LookAt(worldPosition: crate::UnityEngine::Vector3, worldUp: crate::UnityEngine::Vector3);
            static fn Internal_LookAt_Injected(_unity_self: crate::System::IntPtr, worldPosition: __il::ByRef<crate::UnityEngine::Vector3>, worldUp: __il::ByRef<crate::UnityEngine::Vector3>);
            static fn InverseTransformDirection_Injected(_unity_self: crate::System::IntPtr, direction: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn InverseTransformDirection_Vector3_0(direction: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "InverseTransformDirection";
            inst fn InverseTransformDirection_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "InverseTransformDirection";
            inst fn InverseTransformDirectionsInternal(directions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedDirections: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn InverseTransformDirectionsInternal_Injected(_unity_self: crate::System::IntPtr, directions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedDirections: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn InverseTransformDirections_ReadOnlySpan_1_Span_1_0(directions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedDirections: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformDirections";
            inst fn InverseTransformDirections_Span_1_1(directions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformDirections";
            static fn InverseTransformPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn InverseTransformPoint_Vector3_0(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "InverseTransformPoint";
            inst fn InverseTransformPoint_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "InverseTransformPoint";
            inst fn InverseTransformPointsInternal(positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedPositions: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn InverseTransformPointsInternal_Injected(_unity_self: crate::System::IntPtr, positions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedPositions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn InverseTransformPoints_ReadOnlySpan_1_Span_1_0(positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedPositions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformPoints";
            inst fn InverseTransformPoints_Span_1_1(positions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformPoints";
            static fn InverseTransformVector_Injected(_unity_self: crate::System::IntPtr, vector: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn InverseTransformVector_Vector3_0(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "InverseTransformVector";
            inst fn InverseTransformVector_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "InverseTransformVector";
            inst fn InverseTransformVectorsInternal(vectors: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedVectors: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn InverseTransformVectorsInternal_Injected(_unity_self: crate::System::IntPtr, vectors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedVectors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn InverseTransformVectors_ReadOnlySpan_1_Span_1_0(vectors: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedVectors: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformVectors";
            inst fn InverseTransformVectors_Span_1_1(vectors: crate::System::Span_1<crate::UnityEngine::Vector3>) = "InverseTransformVectors";
            inst fn IsChildOf(parent: __il::Gc<crate::UnityEngine::Transform>) -> bool;
            static fn IsChildOf_Injected(_unity_self: crate::System::IntPtr, parent: crate::System::IntPtr) -> bool;
            inst fn IsConstrainProportionsScale() -> bool;
            static fn IsConstrainProportionsScale_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn IsNonUniformScaleTransform() -> bool;
            static fn IsNonUniformScaleTransform_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn LookAt_Transform1(target: __il::Gc<crate::UnityEngine::Transform>) = "LookAt";
            inst fn LookAt_Transform_Vector3_0(target: __il::Gc<crate::UnityEngine::Transform>, worldUp: crate::UnityEngine::Vector3) = "LookAt";
            inst fn LookAt_Vector3_3(worldPosition: crate::UnityEngine::Vector3) = "LookAt";
            inst fn LookAt_Vector3_Vector3_2(worldPosition: crate::UnityEngine::Vector3, worldUp: crate::UnityEngine::Vector3) = "LookAt";
            inst fn MoveAfterSibling(transform: __il::Gc<crate::UnityEngine::Transform>, notifyEditorAndMarkDirty: bool);
            static fn MoveAfterSibling_Injected(_unity_self: crate::System::IntPtr, transform: crate::System::IntPtr, notifyEditorAndMarkDirty: bool);
            ctor fn New();
            inst fn RotateAroundInternal(axis: crate::UnityEngine::Vector3, angle: f32);
            static fn RotateAroundInternal_Injected(_unity_self: crate::System::IntPtr, axis: __il::ByRef<crate::UnityEngine::Vector3>, angle: f32);
            inst fn RotateAroundLocal(axis: crate::UnityEngine::Vector3, angle: f32);
            static fn RotateAroundLocal_Injected(_unity_self: crate::System::IntPtr, axis: __il::ByRef<crate::UnityEngine::Vector3>, angle: f32);
            static fn RotateAround_Injected(_unity_self: crate::System::IntPtr, axis: __il::ByRef<crate::UnityEngine::Vector3>, angle: f32);
            inst fn RotateAround_Vector3_f32_0(point: crate::UnityEngine::Vector3, axis: crate::UnityEngine::Vector3, angle: f32) = "RotateAround";
            inst fn RotateAround_f32_1(axis: crate::UnityEngine::Vector3, angle: f32) = "RotateAround";
            inst fn Rotate_Vector3_1(eulers: crate::UnityEngine::Vector3) = "Rotate";
            inst fn Rotate_Vector3_Space0(eulers: crate::UnityEngine::Vector3, relativeTo: crate::UnityEngine::Space) = "Rotate";
            inst fn Rotate_Vector3_f32_5(axis: crate::UnityEngine::Vector3, angle: f32) = "Rotate";
            inst fn Rotate_Vector3_f32_Space4(axis: crate::UnityEngine::Vector3, angle: f32, relativeTo: crate::UnityEngine::Space) = "Rotate";
            inst fn Rotate_f32_f32_f32_3(xAngle: f32, yAngle: f32, zAngle: f32) = "Rotate";
            inst fn Rotate_f32_f32_f32_Space2(xAngle: f32, yAngle: f32, zAngle: f32, relativeTo: crate::UnityEngine::Space) = "Rotate";
            inst fn SendTransformChangedScale();
            static fn SendTransformChangedScale_Injected(_unity_self: crate::System::IntPtr);
            inst fn SetAsFirstSibling();
            static fn SetAsFirstSibling_Injected(_unity_self: crate::System::IntPtr);
            inst fn SetAsLastSibling();
            static fn SetAsLastSibling_Injected(_unity_self: crate::System::IntPtr);
            inst fn SetConstrainProportionsScale(isLinked: bool);
            static fn SetConstrainProportionsScale_Injected(_unity_self: crate::System::IntPtr, isLinked: bool);
            inst fn SetLocalEulerAngles(euler: crate::UnityEngine::Vector3, order: crate::UnityEngine::RotationOrder);
            static fn SetLocalEulerAngles_Injected(_unity_self: crate::System::IntPtr, euler: __il::ByRef<crate::UnityEngine::Vector3>, order: crate::UnityEngine::RotationOrder);
            inst fn SetLocalEulerHint(euler: crate::UnityEngine::Vector3);
            static fn SetLocalEulerHint_Injected(_unity_self: crate::System::IntPtr, euler: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn SetLocalPositionAndRotation(localPosition: crate::UnityEngine::Vector3, localRotation: crate::UnityEngine::Quaternion);
            static fn SetLocalPositionAndRotation_Injected(_unity_self: crate::System::IntPtr, localPosition: __il::ByRef<crate::UnityEngine::Vector3>, localRotation: __il::ByRef<crate::UnityEngine::Quaternion>);
            static fn SetParent_Injected(_unity_self: crate::System::IntPtr, parent: crate::System::IntPtr, worldPositionStays: bool);
            inst fn SetParent_Transform0(p: __il::Gc<crate::UnityEngine::Transform>) = "SetParent";
            inst fn SetParent__cordl_bool1(parent: __il::Gc<crate::UnityEngine::Transform>, worldPositionStays: bool) = "SetParent";
            inst fn SetPositionAndRotation(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            static fn SetPositionAndRotation_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, rotation: __il::ByRef<crate::UnityEngine::Quaternion>);
            inst fn SetRotationOrderInternal(rotationOrder: crate::UnityEngine::RotationOrder);
            static fn SetRotationOrderInternal_Injected(_unity_self: crate::System::IntPtr, rotationOrder: crate::UnityEngine::RotationOrder);
            inst fn SetSiblingIndex(index: i32);
            static fn SetSiblingIndex_Injected(_unity_self: crate::System::IntPtr, index: i32);
            static fn TransformDirection_Injected(_unity_self: crate::System::IntPtr, direction: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn TransformDirection_Vector3_0(direction: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "TransformDirection";
            inst fn TransformDirection_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "TransformDirection";
            inst fn TransformDirectionsInternal(directions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedDirections: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn TransformDirectionsInternal_Injected(_unity_self: crate::System::IntPtr, directions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedDirections: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn TransformDirections_ReadOnlySpan_1_Span_1_0(directions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedDirections: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformDirections";
            inst fn TransformDirections_Span_1_1(directions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformDirections";
            static fn TransformPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn TransformPoint_Vector3_0(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "TransformPoint";
            inst fn TransformPoint_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "TransformPoint";
            inst fn TransformPointsInternal(positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedPositions: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn TransformPointsInternal_Injected(_unity_self: crate::System::IntPtr, positions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedPositions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn TransformPoints_ReadOnlySpan_1_Span_1_0(positions: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedPositions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformPoints";
            inst fn TransformPoints_Span_1_1(positions: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformPoints";
            static fn TransformVector_Injected(_unity_self: crate::System::IntPtr, vector: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn TransformVector_Vector3_0(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "TransformVector";
            inst fn TransformVector_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::UnityEngine::Vector3 = "TransformVector";
            inst fn TransformVectorsInternal(vectors: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedVectors: crate::System::Span_1<crate::UnityEngine::Vector3>);
            static fn TransformVectorsInternal_Injected(_unity_self: crate::System::IntPtr, vectors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, transformedVectors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn TransformVectors_ReadOnlySpan_1_Span_1_0(vectors: crate::System::ReadOnlySpan_1<crate::UnityEngine::Vector3>, transformedVectors: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformVectors";
            inst fn TransformVectors_Span_1_1(vectors: crate::System::Span_1<crate::UnityEngine::Vector3>) = "TransformVectors";
            inst fn Translate_Vector3_1(translation: crate::UnityEngine::Vector3) = "Translate";
            inst fn Translate_Vector3_Space0(translation: crate::UnityEngine::Vector3, relativeTo: crate::UnityEngine::Space) = "Translate";
            inst fn Translate_Vector3_Transform4(translation: crate::UnityEngine::Vector3, relativeTo: __il::Gc<crate::UnityEngine::Transform>) = "Translate";
            inst fn Translate_f32_f32_f32_3(x: f32, y: f32, z: f32) = "Translate";
            inst fn Translate_f32_f32_f32_Space2(x: f32, y: f32, z: f32, relativeTo: crate::UnityEngine::Space) = "Translate";
            inst fn Translate_f32_f32_f32_Transform5(x: f32, y: f32, z: f32, relativeTo: __il::Gc<crate::UnityEngine::Transform>) = "Translate";
            inst fn _ctor() = ".ctor";
            inst fn get_childCount() -> i32;
            static fn get_childCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_constrainProportionsScale() -> bool;
            inst fn get_eulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_forward() -> crate::UnityEngine::Vector3;
            inst fn get_hasChanged() -> bool;
            static fn get_hasChanged_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hierarchyCapacity() -> i32;
            inst fn get_hierarchyCount() -> i32;
            inst fn get_localEulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            static fn get_localPosition_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_localRotation() -> crate::UnityEngine::Quaternion;
            static fn get_localRotation_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn get_localScale() -> crate::UnityEngine::Vector3;
            static fn get_localScale_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_localToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_localToWorldMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn get_lossyScale() -> crate::UnityEngine::Vector3;
            static fn get_lossyScale_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_parentInternal() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            static fn get_position_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_right() -> crate::UnityEngine::Vector3;
            inst fn get_root() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_rotationOrder() -> crate::UnityEngine::RotationOrder;
            static fn get_rotation_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn get_up() -> crate::UnityEngine::Vector3;
            inst fn get_worldToLocalMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_worldToLocalMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn internal_getHierarchyCapacity() -> i32;
            static fn internal_getHierarchyCapacity_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn internal_getHierarchyCount() -> i32;
            static fn internal_getHierarchyCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn internal_setHierarchyCapacity(value: i32);
            static fn internal_setHierarchyCapacity_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_constrainProportionsScale(value: bool);
            inst fn set_eulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_forward(value: crate::UnityEngine::Vector3);
            inst fn set_hasChanged(value: bool);
            static fn set_hasChanged_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_hierarchyCapacity(value: i32);
            inst fn set_localEulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_localPosition(value: crate::UnityEngine::Vector3);
            static fn set_localPosition_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_localRotation(value: crate::UnityEngine::Quaternion);
            static fn set_localRotation_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Quaternion>);
            inst fn set_localScale(value: crate::UnityEngine::Vector3);
            static fn set_localScale_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_parent(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_parentInternal(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            static fn set_position_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_right(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
            inst fn set_rotationOrder(value: crate::UnityEngine::RotationOrder);
            static fn set_rotation_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Quaternion>);
            inst fn set_up(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Transform+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine", "Transform/Enumerator", feature = "UnityEngine+Transform+Enumerator")]
    class Transform_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub outer: __il::Gc<crate::UnityEngine::Transform>,
            pub currentIndex: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(outer: __il::Gc<crate::UnityEngine::Transform>);
            inst fn Reset();
            inst fn _ctor(outer: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
