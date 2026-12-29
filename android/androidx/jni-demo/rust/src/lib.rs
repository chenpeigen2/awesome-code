use jni::errors::{Result, ThrowRuntimeExAndDefault};
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jbyte, jint, jlong};
use jni::EnvUnowned;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_getStringFromRust<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> JString<'local> {
    env.with_env(|env| -> Result<_> { JString::from_str(env, "Hello from Rust JNI!") })
        .resolve::<ThrowRuntimeExAndDefault>()
}

// 纯计算方法不调用任何 JNI API，所以不需要把 EnvUnowned 升级为 Env
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_add(
    _env: EnvUnowned,
    _class: JClass,
    a: jint,
    b: jint,
) -> jint {
    a + b
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_multiply(
    _env: EnvUnowned,
    _class: JClass,
    a: jint,
    b: jint,
) -> jint {
    a * b
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_fibonacci(
    _env: EnvUnowned,
    _class: JClass,
    n: jint,
) -> jlong {
    if n <= 1 {
        return n as jlong;
    }
    let mut a: jlong = 0;
    let mut b: jlong = 1;
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    b
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_reverseString<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    input: JString<'local>,
) -> JString<'local> {
    env.with_env(|env| -> Result<_> {
        let input_str: String = input.to_string();
        let reversed: String = input_str.chars().rev().collect();
        JString::from_str(env, &reversed)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_xorEncrypt<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    data: JByteArray<'local>,
    key: jbyte,
) -> JByteArray<'local> {
    env.with_env(|env| -> Result<_> {
        let len = data.len(env)?;
        let mut bytes = vec![0i8; len];
        data.get_region(env, 0, &mut bytes)?;

        for b in bytes.iter_mut() {
            *b ^= key;
        }

        let result = JByteArray::new(env, len)?;
        result.set_region(env, 0, &bytes)?;
        Ok(result)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_peter_jni_demo_rust_RustNativeLib_isPrime(
    _env: EnvUnowned,
    _class: JClass,
    n: jint,
) -> jboolean {
    if n < 2 {
        return false;
    }
    if n < 4 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i: jint = 5;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}
