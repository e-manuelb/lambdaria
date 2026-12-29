//! The way into a program that the page downloads the first time its
//! entry is pressed: what happens to the file, what stands on the screen
//! meanwhile and who has the focus. No browser here, so the tests go through
//! every order of things.
//!
//! The moderation panel (`panel_door.rs`), the project panel
//! (`project_door.rs`) and the windows of a group (`group_door.rs`) each have
//! one, and add their own rules of who may open them and what the two sides
//! say.

use crate::envelope::Unread;

/// How long the page waits for a program before it says that it did not load.
pub const LIMIT_MS: f64 = 30_000.0;

/// The file of the program.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum File {
    /// Never asked for, or the last try broke.
    #[default]
    Missing,
    /// On its way. `slow` once a player waited [`LIMIT_MS`] for it.
    Coming { slow: bool },
    /// Running, and it listens.
    Here,
    /// The server has a newer one, which does not go with this page. Asking
    /// again would bring the same: only a new page helps.
    OtherVersion,
}

/// What stands over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Window {
    #[default]
    Shut,
    /// The page's own window, "Loading…", since this time.
    Waiting { since: f64 },
    /// The page's own window, saying why there is no panel.
    Failed(Why),
    /// The program's window. The page draws nothing.
    Open,
}

impl Window {
    pub fn is_open(self) -> bool {
        self != Window::Shut
    }

    /// Whether the page draws the window itself.
    pub fn is_the_pages(self) -> bool {
        matches!(self, Window::Waiting { .. } | Window::Failed(_))
    }
}

/// Why there is no panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// It took too long. It may still come.
    Slow,
    /// It could not be downloaded or started, or it stopped working.
    Broken,
    /// The game was updated since this page was loaded.
    OtherVersion,
}

/// What the page has to do now, whichever program it is about.
// Book ch. 6 (enums): what the door decides is a value, which a test compares
// and the page carries out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Download the program. The number names this try: what an older one
    /// brings counts no more. From the second on the address must be a new
    /// one, as a browser may remember that an address failed.
    Load(u32),
    /// Ask [`FileDoor::tick`] when [`LIMIT_MS`] have passed.
    Timer,
    /// Tell the program to open, with what the page knows now.
    Open,
    /// Tell it that Escape was pressed.
    Escape,
    /// Tell it to close.
    Close,
    /// Let go of the program and clear what it drew.
    Forget,
    /// The focus goes to the page's own window.
    FocusDialog,
    /// The focus goes back to the button that opened it.
    FocusBack,
}

/// See the top of this file.
#[derive(Debug, Default)]
pub struct FileDoor {
    file: File,
    window: Window,
    /// How many times the file was asked for.
    tries: u32,
}

impl FileDoor {
    pub fn window(&self) -> Window {
        self.window
    }

    /// Whether there is a program to read a message. One that comes later
    /// learns it all from the message that opens it.
    pub fn listens(&self) -> bool {
        self.file == File::Here
    }

    /// The entry was pressed, by a player who may. Nothing else starts a
    /// download.
    pub fn press(&mut self, now: f64) -> Vec<Step> {
        // A second press finds the window there.
        if self.window.is_open() {
            return Vec::new();
        }
        self.go_in(now)
    }

    /// "Try again" was pressed.
    pub fn retry(&mut self, now: f64) -> Vec<Step> {
        if !matches!(self.window, Window::Failed(Why::Slow | Why::Broken)) {
            return Vec::new();
        }
        let mut steps = self.go_in(now);
        if self.window.is_the_pages() {
            // The button that had the focus is gone.
            steps.push(Step::FocusDialog);
        }
        steps
    }

    /// Opens the program, or the window that waits for it.
    fn go_in(&mut self, now: f64) -> Vec<Step> {
        match self.file {
            File::Here => {
                self.window = Window::Open;
                vec![Step::Open]
            }
            File::OtherVersion => {
                self.window = Window::Failed(Why::OtherVersion);
                Vec::new()
            }
            // Closed and opened again: the same download goes on.
            File::Coming { slow: false } => {
                self.window = Window::Waiting { since: now };
                vec![Step::Timer]
            }
            File::Missing | File::Coming { slow: true } => {
                self.tries += 1;
                self.file = File::Coming { slow: false };
                self.window = Window::Waiting { since: now };
                vec![Step::Load(self.tries), Step::Timer]
            }
        }
    }

    /// The close button, a tap on the veil or Escape on the page's own
    /// window. A file on its way still comes, and opens nothing.
    pub fn cancel(&mut self) -> Vec<Step> {
        if !self.window.is_the_pages() {
            return Vec::new();
        }
        self.window = Window::Shut;
        vec![Step::FocusBack]
    }

    /// Escape with one of the two windows open. In the program it is one step
    /// back, and the program says when that closed it.
    pub fn escape(&mut self) -> Vec<Step> {
        match self.window {
            Window::Open => vec![Step::Escape],
            _ => self.cancel(),
        }
    }

    /// The window goes, and whoever asks has the focus already.
    pub fn shut(&mut self) {
        self.window = Window::Shut;
    }

    /// The time is `now`: maybe the wait was too long.
    pub fn tick(&mut self, now: f64) {
        // A timer of an earlier wait finds a younger one, and does nothing.
        if let Window::Waiting { since } = self.window
            && now - since >= LIMIT_MS
        {
            self.window = Window::Failed(Why::Slow);
            self.file = File::Coming { slow: true };
        }
    }

    /// Whether what comes of this try still counts.
    pub fn is_current(&self, load: u32) -> bool {
        load == self.tries && matches!(self.file, File::Coming { .. } | File::Here)
    }

    /// Try number `load` could not be downloaded or started, or the program
    /// it brought stopped working.
    pub fn broke(&mut self, load: u32) -> Vec<Step> {
        if !self.is_current(load) {
            return Vec::new();
        }
        self.lose(File::Missing, Why::Broken)
    }

    /// There is no program to talk to: `file` says what is known of it.
    fn lose(&mut self, file: File, why: Why) -> Vec<Step> {
        self.file = file;
        if self.window.is_open() {
            self.window = Window::Failed(why);
        }
        vec![Step::Forget]
    }

    /// The program of try number `load` said something the page cannot read.
    pub fn unread(&mut self, load: u32, unread: Unread) -> Vec<Step> {
        // One that listens already is of this version: a defect of one
        // message does not take the whole program away.
        if !self.is_current(load) || self.listens() {
            return Vec::new();
        }
        match unread {
            Unread::OtherVersion(_) | Unread::Unknown => {
                self.lose(File::OtherVersion, Why::OtherVersion)
            }
            Unread::Broken => self.broke(load),
        }
    }

    /// It is loaded and listens.
    pub fn ready(&mut self) -> Vec<Step> {
        self.file = File::Here;
        match self.window {
            Window::Waiting { .. } => {
                self.window = Window::Open;
                vec![Step::Open]
            }
            // Too late, or no longer wanted: nothing opens by itself.
            _ => Vec::new(),
        }
    }

    /// It is on the screen.
    pub fn opened(&self) -> Vec<Step> {
        if self.window.is_open() {
            Vec::new()
        } else {
            // Closed meanwhile: it must not stay over the game.
            vec![Step::Close]
        }
    }

    /// It is gone from the screen.
    pub fn closed(&mut self) -> Vec<Step> {
        if self.window != Window::Open {
            // The page closed it, and the focus is where it should be.
            return Vec::new();
        }
        self.window = Window::Shut;
        vec![Step::FocusBack]
    }

    /// A door with `window` on the screen and nothing behind it, for the
    /// screenshots of the page's own window.
    #[cfg(debug_assertions)]
    pub fn made_up(window: Window) -> FileDoor {
        FileDoor {
            window,
            ..FileDoor::default()
        }
    }
}
