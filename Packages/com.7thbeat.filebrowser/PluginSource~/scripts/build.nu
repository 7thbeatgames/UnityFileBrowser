def main [target_name: string = $nu.os-info.name] {
    let target = match $target_name {
        "windows" => "windows"
        "macos" => "macos"
        "linux" => "linux"
        $os => { error make { msg: $"Unsupported os: ($os)" } }
    }

    run_build $target
}

def run_build [target: string] {
     let out_dir = $env.FILE_PWD | path dirname | path dirname | path join Plugins

    print $out_dir

    do --capture-errors {
        match $target {
            "windows" => {
                rustup target add x86_64-pc-windows-gnu
                rustup target add i686-pc-windows-gnu

                cargo build --release --target x86_64-pc-windows-gnu
                cargo build --release --target i686-pc-windows-gnu

                cp target/x86_64-pc-windows-gnu/release/ufb.dll ($out_dir | path join x86_64/ufb.dll)
                cp target/i686-pc-windows-gnu/release/ufb.dll ($out_dir | path join i686/ufb.dll)
            }
            "linux" => {
                rustup target add x86_64-unknown-linux-gnu
                cargo build --release --target x86_64-unknown-linux-gnu

                cp target/x86_64-unknown-linux-gnu/release/libufb.so ($out_dir | path join x86_64/libufb.so)
            }
            "macos" => {
                cargo build --release --target x86_64-apple-darwin
                cargo build --release --target aarch64-apple-darwin
        
                let target = ($out_dir | path join ufb.dylib);
        
                lipo -create target/x86_64-apple-darwin/release/libufb.dylib target/aarch64-apple-darwin/release/libufb.dylib -output $target
            }
        }
    }   
}

