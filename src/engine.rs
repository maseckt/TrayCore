use ksni::{Handle, Icon, MenuItem, Tray, TrayMethods, menu::StandardItem};
use tokio::sync::mpsc::UnboundedSender;

pub struct Running {
    quit: Box<dyn Fn() + Send + Sync>,
    task: tokio::task::JoinHandle<()>,
}

impl Running {
    pub fn active(&self) -> bool {
        !self.task.is_finished()
    }

    pub async fn stop(self) {
        (self.quit)();
        if let Err(error) = self.task.await {
            eprintln!("Plugin stopped unexpectedly: {error}");
        }
    }
}

/// Return only after registration. Both CLI stop and menu Quit use the
/// controller's cleanup path before releasing the SNI name.
pub async fn serve<
    T: Tray,
    C: Copy + Send + Sync + 'static,
    F: Future<Output = ()> + Send + 'static,
>(
    tray: T,
    tx: UnboundedSender<C>,
    quit_command: C,
    controller: impl FnOnce(Handle<T>) -> F,
) -> Result<Running, ksni::Error> {
    let handle = tray.assume_sni_available(true).spawn().await?;
    let future = controller(handle.clone());
    let task = tokio::spawn(async move {
        future.await;
        handle.shutdown().await;
    });
    Ok(Running {
        quit: Box::new(move || {
            let _ = tx.send(quit_command);
        }),
        task,
    })
}

pub fn label<T: Tray>(text: String) -> MenuItem<T> {
    StandardItem {
        label: text,
        enabled: false,
        ..Default::default()
    }
    .into()
}

pub fn quit<T: Tray, C: Copy + Send + 'static>(tx: UnboundedSender<C>, command: C) -> MenuItem<T> {
    StandardItem {
        label: "Quit".into(),
        activate: Box::new(move |_| {
            let _ = tx.send(command);
        }),
        ..Default::default()
    }
    .into()
}

/// Build a monochrome ARGB icon from a square alpha mask.
pub fn icon(size: i32, alpha: impl Iterator<Item = u8>) -> Vec<Icon> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for a in alpha {
        data.extend_from_slice(&[a, 245, 245, 245]);
    }
    debug_assert_eq!(data.len(), (size * size * 4) as usize);
    vec![Icon {
        width: size,
        height: size,
        data,
    }]
}
