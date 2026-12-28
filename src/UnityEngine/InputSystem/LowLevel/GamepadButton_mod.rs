use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+GamepadButton")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "GamepadButton")]
    enum GamepadButton: i32 {
        DpadUp = 0i32,
        DpadDown = 1i32,
        DpadLeft = 2i32,
        DpadRight = 3i32,
        North = 4i32,
        B = 5i32,
        A = 6i32,
        Square = 7i32,
        LeftStick = 8i32,
        RightStick = 9i32,
        LeftShoulder = 10i32,
        RightShoulder = 11i32,
        Start = 12i32,
        Select = 13i32,
        LeftTrigger = 32i32,
        RightTrigger = 33i32,
        ;
        Triangle = North,
        Y = North,
        Circle = B,
        East = B,
        Cross = A,
        South = A,
        West = Square,
        X = Square,
    }
}
