//! 汐光「现在层」的时序：只做判断，不画像素，不碰 Windows。
//!
//! 新出现的事先稳住半秒，不让鼠标掠过就闪出来；同身份的心跳只更新内容，
//! 不把倒计时或显现重头再来；更高的注意力可以打断，等它退场再让位。

use std::borrow::Cow;

pub(crate) const SWITCH_DELAY: f64 = 0.18;
pub(crate) const ENTER: f64 = 0.22;
pub(crate) const LINGER: f64 = 1.2;
pub(crate) const LEAVE: f64 = 0.18;

/// 此刻可以放进「现在层」的真实状态。没有进行中的任务就没有 Agent 层。
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Signal {
    Focus {
        title: String,
        rest: bool,
        remaining: f64,
        total: f64,
    },
    Media {
        source: String,
        title: String,
        artist: String,
        elapsed: Option<f64>,
        duration: Option<f64>,
    },
    Agent {
        title: String,
        waiting: usize,
        submitting: bool,
        failed: bool,
        /// 来自任务状态页的新鲜 Running；与待确认同属一个 Agent 身份。
        running: bool,
    },
}

pub(crate) enum Leaving {
    Expired,
    Preempted,
}

pub(crate) struct Shown {
    pub(crate) signal: Signal,
    pub(crate) opacity: f32,
    pub(crate) absent: f64,
    pub(crate) leaving: Option<Leaving>,
}

pub(crate) struct Pending {
    pub(crate) id: String,
    pub(crate) signal: Signal,
    pub(crate) elapsed: f64,
}

impl Signal {
    pub(crate) fn identity(&self) -> Cow<'_, str> {
        match self {
            Self::Focus { .. } => Cow::Borrowed("focus"),
            Self::Agent { .. } => Cow::Borrowed("agent"),
            Self::Media {
                source,
                title,
                artist,
                ..
            } => Cow::Owned(format!("media:{source}\u{1f}{title}\u{1f}{artist}")),
        }
    }

    pub(crate) fn priority(&self) -> u8 {
        match self {
            Self::Agent { waiting, submitting, failed, .. }
                if *waiting > 0 || *submitting || *failed => 2,
            Self::Agent { .. } => 1,
            Self::Focus { .. } => 1,
            Self::Media { .. } => 0,
        }
    }

    pub(crate) fn width(&self) -> f32 {
        match self {
            Self::Agent { .. } => 320.0,
            Self::Media { .. } => 292.0,
            Self::Focus { .. } => 248.0,
        }
    }
}

#[derive(Default)]
pub(crate) struct Arbiter {
    pub(crate) current: Option<Shown>,
    pub(crate) pending: Option<Pending>,
}

impl Arbiter {
    /// `incoming` 是此刻仍然成立的真实状态。不轮询，不保存上一次的画面来冒充现在。
    pub(crate) fn step(&mut self, incoming: &[Signal], dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        // 同级按调用方给出的先后顺序，先到先得；不能被后排的同等注意力顶掉。
        let best = incoming.iter().fold(None, |best: Option<&Signal>, signal| {
            if best.is_none_or(|current| signal.priority() > current.priority()) { Some(signal) } else { best }
        }).cloned();

        if let Some(cur) = self.current.as_mut() {
            // 同一个 Agent 可能同时带来「在跑」和「等你确认」；后者优先，
            // 不能因为输入里先出现前者，就把刚接手的等待状态改回运行中。
            let refreshed = incoming
                .iter()
                .filter(|s| s.identity() == cur.signal.identity())
                .fold(None, |best: Option<&Signal>, signal| {
                    if best.is_none_or(|current| signal.priority() > current.priority()) { Some(signal) } else { best }
                })
                .cloned();
            if matches!(cur.leaving, Some(Leaving::Expired)) && refreshed.is_some() {
                cur.leaving = None;
                cur.absent = 0.0;
            }
            if cur.leaving.is_some() {
                cur.opacity = (cur.opacity - dt as f32 / LEAVE as f32).max(0.0);
                if cur.opacity <= 0.0 {
                    self.current = None;
                    self.pending = None;
                    return;
                }
                // 退场的是旧主角的最后一帧；预占的新信号不能趁淡出覆盖它的内容。
                return;
            }
            if let Some(sig) = refreshed {
                cur.signal = sig;
                cur.absent = 0.0;
            }

            let higher = best
                .as_ref()
                .filter(|s| s.identity() != cur.signal.identity() && s.priority() > cur.signal.priority())
                .cloned();
            if let Some(sig) = higher {
                match &mut self.pending {
                    Some(p) if p.id == sig.identity().as_ref() => {
                        p.elapsed += dt;
                        p.signal = sig;
                    }
                    slot => {
                        *slot = Some(Pending {
                            id: sig.identity().into_owned(),
                            signal: sig,
                            elapsed: dt,
                        });
                    }
                }
                if self.pending.as_ref().is_some_and(|p| p.elapsed >= SWITCH_DELAY) {
                    cur.leaving = Some(Leaving::Preempted);
                    self.pending = None;
                }
                return;
            }

            self.pending = None;
            cur.opacity = (cur.opacity + dt as f32 / ENTER as f32).min(1.0);
            cur.absent += dt;
            if cur.absent >= LINGER {
                cur.leaving = Some(Leaving::Expired);
            }
            return;
        }

        let Some(sig) = best else {
            self.pending = None;
            return;
        };
        match &mut self.pending {
            Some(p) if p.id == sig.identity().as_ref() => {
                p.elapsed += dt;
                p.signal = sig;
            }
            slot => {
                *slot = Some(Pending {
                    id: sig.identity().into_owned(),
                    signal: sig,
                    elapsed: dt,
                });
            }
        }
        if self.pending.as_ref().is_some_and(|p| p.elapsed >= SWITCH_DELAY) {
            let pending = self.pending.take().expect("pending was just read");
            self.current = Some(Shown {
                signal: pending.signal,
                opacity: (dt as f32 / ENTER as f32).min(1.0),
                absent: 0.0,
                leaving: None,
            });
        }
    }

    pub(crate) fn visible(&self) -> Option<(&Signal, f32)> {
        self.current
            .as_ref()
            .filter(|s| s.opacity > 0.0)
            .map(|s| (&s.signal, s.opacity))
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn focus(remaining: f64) -> Signal {
        Signal::Focus {
            title: "专注中".into(),
            rest: false,
            remaining,
            total: 1500.0,
        }
    }

    fn media(title: &str, elapsed: f64) -> Signal {
        Signal::Media {
            source: "music".into(),
            title: title.into(),
            artist: "artist".into(),
            elapsed: Some(elapsed),
            duration: Some(200.0),
        }
    }

    fn agent(waiting: usize) -> Signal {
        Signal::Agent {
            title: "任务".into(),
            waiting,
            submitting: false,
            failed: false,
            running: false,
        }
    }

    fn tick(a: &mut Arbiter, sigs: &[Signal], seconds: f32) {
        let steps = (seconds * 60.0).round() as usize;
        for _ in 0..steps {
            a.step(sigs, 1.0 / 60.0);
        }
    }

    #[test]
    fn a_brief_appearance_never_reaches_the_glass() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        tick(&mut a, std::slice::from_ref(&f), 0.12);
        assert!(a.visible().is_none());
        tick(&mut a, &[], 0.1);
        tick(&mut a, std::slice::from_ref(&f), 0.15);
        assert!(a.visible().is_none());
    }

    #[test]
    fn sustained_truth_fades_in_once() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        tick(&mut a, std::slice::from_ref(&f), 0.7);
        let (s, alpha) = a.visible().expect("sustained focus is shown");
        assert!(matches!(s, Signal::Focus { .. }));
        assert!((alpha - 1.0).abs() < 0.001, "alpha {alpha}");
        assert_eq!(a.current.as_ref().unwrap().signal, f);
    }

    #[test]
    fn same_identity_updates_contents_without_restarting() {
        let mut a = Arbiter::default();
        tick(&mut a, &[focus(100.0)], 0.8);
        tick(&mut a, &[focus(95.0)], 0.05);
        let (s, alpha) = a.visible().unwrap();
        assert!(matches!(s, Signal::Focus { remaining, .. } if (*remaining - 95.0).abs() < 1e-6));
        assert!((alpha - 1.0).abs() < 1e-6);
    }

    #[test]
    fn higher_attention_preempts_only_after_a_hold() {
        let mut a = Arbiter::default();
        let m = media("song", 1.0);
        tick(&mut a, std::slice::from_ref(&m), 0.8);
        tick(&mut a, &[m.clone(), agent(1)], 0.1);
        assert!(matches!(a.visible().unwrap().0, Signal::Media { .. }));
        assert!(matches!(a.pending, Some(Pending { .. })));
        tick(&mut a, &[m, agent(1)], 1.0);
        let (s, alpha) = a.visible().unwrap();
        assert!(matches!(s, Signal::Agent { waiting: 1, .. }), "got {:?}", s);
        assert!((alpha - 1.0).abs() < 0.001);
    }

    #[test]
    fn lower_attention_never_preempts() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        tick(&mut a, std::slice::from_ref(&f), 0.8);
        tick(&mut a, &[f, media("song", 1.0)], 1.0);
        assert!(matches!(a.visible().unwrap().0, Signal::Focus { .. }));
    }

    #[test]
    fn disappearing_truth_lingers_then_leaves() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        tick(&mut a, std::slice::from_ref(&f), 0.8);
        tick(&mut a, &[], 1.25);
        assert!(matches!(a.visible().unwrap().0, Signal::Focus { .. }));
        assert!(matches!(a.current.as_ref().unwrap().leaving, Some(Leaving::Expired)));
        tick(&mut a, &[], 0.3);
        assert!(a.visible().is_none());
    }

    #[test]
    fn an_expiring_signal_can_return_before_it_fades_away() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        tick(&mut a, std::slice::from_ref(&f), 0.8);
        tick(&mut a, &[], 1.23);
        let before = a.visible().unwrap().1;
        assert!(before < 1.0 && before > 0.0);
        tick(&mut a, std::slice::from_ref(&f), 0.2);
        let (_, alpha) = a.visible().unwrap();
        assert!((alpha - 1.0).abs() < 0.001);
        assert!(a.current.as_ref().unwrap().leaving.is_none());
    }

    #[test]
    fn running_agent_yields_to_focus_but_waiting_agent_takes_attention() {
        let mut a = Arbiter::default();
        let f = focus(100.0);
        let running = Signal::Agent { title: "Codex".into(), waiting: 0, submitting: false, failed: false, running: true };
        tick(&mut a, &[f.clone(), running.clone()], 0.8);
        assert!(matches!(a.visible().unwrap().0, Signal::Focus { .. }));
        tick(&mut a, &[f.clone(), running.clone()], 0.8);
        assert!(matches!(a.visible().unwrap().0, Signal::Focus { .. }), "同级的运行任务不抢走已开始的专注");
        tick(&mut a, &[f, running, agent(1)], 0.8);
        assert!(matches!(a.visible().unwrap().0, Signal::Agent { waiting: 1, running: false, .. }), "got {:?}", a.visible().map(|(s,_)|s));
        // 确认后仍由同一个任务运行，换文案不重播入场。
        let before = a.visible().unwrap().1;
        tick(&mut a, &[Signal::Agent { title: "Codex".into(), waiting: 0, submitting: false, failed: false, running: true }], 0.03);
        let (s, alpha) = a.visible().unwrap();
        assert!(matches!(s, Signal::Agent { running: true, .. }));
        assert!(alpha >= before && alpha > 0.9);
    }

    #[test]
    fn a_new_track_waits_for_the_old_one_to_leave() {
        let mut a = Arbiter::default();
        let first = media("first", 20.0);
        let second = media("second", 0.0);
        tick(&mut a, std::slice::from_ref(&first), 0.8);
        tick(&mut a, std::slice::from_ref(&second), 1.15);
        assert!(matches!(a.visible().unwrap().0, Signal::Media { title, .. } if title == "first"));
        tick(&mut a, std::slice::from_ref(&second), 0.4);
        assert!(a.visible().map_or(true, |(s, _)| matches!(s, Signal::Media { title, .. } if title == "second")));
        tick(&mut a, std::slice::from_ref(&second), 0.8);
        assert!(matches!(a.visible().unwrap().0, Signal::Media { title, .. } if title == "second"));
    }
}
