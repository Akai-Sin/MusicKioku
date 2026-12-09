fn main() {
    println!("cargo::rustc-check-cfg=cfg(has_payload_zip)");
    println!("cargo:rerun-if-changed=../assets/icon/icon.ico");
    println!("cargo:rerun-if-changed=payload.zip");
    if std::path::Path::new("payload.zip").exists() {
        println!("cargo::rustc-cfg=has_payload_zip");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The application has no public version number. Compile only its icon and
        // manifest resources; do not generate a Windows VERSIONINFO resource.
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
        let manifest = out.join("musickioku.manifest");
        let rc = out.join("musickioku.rc");
        std::fs::write(&manifest, MANIFEST).expect("write Windows manifest");
        let icon = std::env::current_dir().expect("build directory").join("../assets/icon/icon.ico");
        let resource_path = |p: &std::path::Path| p.to_string_lossy().replace('\\', "/");
        let script = format!("1 ICON \"{}\"\n1 24 \"{}\"\n", resource_path(&icon), resource_path(&manifest));
        std::fs::write(&rc, script).expect("write Windows resource script");
        winresource::WindowsResource::new()
            .set_resource_file(rc.to_str().expect("resource path"))
            .compile()
            .expect("failed to embed installer icon/manifest");
    }
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity version="0.0.0.0" processorArchitecture="*" name="MusicKioku.Setup" type="win32"/>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#;
