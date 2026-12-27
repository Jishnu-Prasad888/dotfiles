// Agent inbox: every agent in one list, most urgent first, with the end of its
// screen beside it and a line to reply, without leaving the tab you're in.
// Up/Down choose. Enter sends the reply, or goes to the agent when the line is
// empty. Esc closes.

import { View, div, svg, image } from "gpui-kit";
import { v_flex, h_flex, InputState, Input } from "gpui-base";
import { agents, panes, hc, run, theme, settings, props, closeOverlay, checking } from "herdr";

const RANK = { blocked: 0, done: 1, working: 2, idle: 3 };
const WORD = { blocked: "Needs you", done: "Finished", working: "Working", idle: "Idle" };
const RULE = /^\s*[─━═]{10,}/;

// Agents put a status glyph before their title.
const clean = (s) => (s ?? "").replace(/^[^\p{L}\p{N}~/]+/u, "").trim();

function age(since) {
  if (!since) return "";
  const m = Math.floor((Date.now() - since) / 60000);
  if (m < 1) return "now";
  if (m < 60) return `${m}m`;
  return m < 1440 ? `${Math.floor(m / 60)}h` : `${Math.floor(m / 1440)}d`;
}

// The end of a screen, without Claude Code's own (empty) input box, since the
// reply line stands in for it. A box with a draft in it stays visible.
function tidy(text) {
  let lines = text.split("\n").map((l) => l.trimEnd());
  const rules = lines.flatMap((l, i) => (RULE.test(l) ? [i] : []));
  const [top, bottom] = rules.slice(-2);
  if (bottom - top === 2 && lines.length - bottom < 8 && /^\s*❯\s*$/.test(lines[top + 1])) lines = lines.slice(0, top);
  while (lines.length && !lines[lines.length - 1]) lines.pop();
  return lines.filter((l, i) => l || lines[i - 1]).slice(-70);
}

export default class AgentInbox extends View {
  init(_props, cx) {
    this.handle = cx.focus_handle();
    this.picked = null;
    this.screen = { address: null, lines: [] };
    this.sending = false;
    this.note = null;
    this.newInput();
    if (checking()) return;
    this.read(cx);
    cx.timer.every(1500, (cx) => this.read(cx));
  }

  newInput() {
    this.input = InputState.new({ placeholder: "Reply, or press Enter to go there" });
    this.input.on("submit", (_e, cx) => this.submit(cx));
    this.input.focus();
  }

  list() {
    return agents()
      .map((a, i) => ({ a, i }))
      .sort((x, y) => (RANK[x.a.status] ?? 4) - (RANK[y.a.status] ?? 4) || x.i - y.i)
      .map((x) => x.a);
  }

  // Kept by address: the list reorders as agents work, the choice must not move.
  current(list = this.list()) {
    const found = list.find((a) => a.address === this.picked);
    if (found) return found;
    if (this.picked) this.note = null;
    const first = list.find((a) => !a.focused) ?? list[0] ?? null;
    this.picked = first?.address ?? null;
    return first;
  }

  pick(address, cx) {
    if (address !== this.picked) this.note = null;
    this.picked = address;
    this.input.focus();
    this.read(cx);
    cx.notify();
  }

  read(cx) {
    const address = this.current()?.address;
    if (!address) return;
    cx.spawn(async (cx) => {
      let lines;
      try {
        const r = await hc(["read", address, "--lines", "60"]);
        lines = r.code === 0 ? tidy(r.stdout) : ["Could not read this terminal."];
      } catch {
        lines = ["Could not read this terminal."];
      }
      if (address !== this.picked) return;
      if (this.screen.address === address && this.screen.lines.join("\n") === lines.join("\n")) return;
      this.screen = { address, lines };
      cx.notify();
    });
  }

  open(agent) {
    closeOverlay(props().overlay);
    run("pane.focus", { pane: agent.pane });
  }

  submit(cx) {
    const agent = this.current();
    const text = this.input.value().trim();
    if (!agent || this.sending) return;
    if (!text) return this.open(agent);
    // A blocked agent shows a dialog: typed text could answer it by accident.
    if (agent.status === "blocked") {
      this.note = { bad: true, text: "It is asking a question. Clear the line and press Enter to answer it there." };
      cx.notify();
      return;
    }
    this.sending = true;
    this.note = { text: "Sending…" };
    cx.notify();
    cx.spawn(async (cx) => {
      let error = null;
      try {
        const r = await hc(["send", agent.address, "--", text]);
        if (r.code !== 0) {
          error = "Not sent.";
          try { error = `Not sent: ${JSON.parse(r.stderr || r.stdout).error.message}`; } catch {}
        }
      } catch {
        error = "Could not confirm it was sent. Check the agent before trying again.";
      }
      this.sending = false;
      this.note = error ? { bad: true, text: error } : { text: `Sent to ${clean(agent.title) || agent.space_name}` };
      if (!error) { this.input.set_value(""); this.input.focus(); }
      this.read(cx);
      cx.notify();
    });
  }

  status(t, status) {
    const slot = h_flex().w(14).flex_none().justify_center().items_center();
    if (status === "working") return slot.child(svg("mods/workspace-chrome/spinner.svg").size(12).text_color(t.working).spin(900));
    const dot = div().size(8).rounded_full();
    return slot.child(status === "idle" ? dot.border(1.5).border_color(t.idle) : dot.bg(t[status] ?? t.dim));
  }

  icon(t, program) {
    if (!program?.icon) return div().size(15).flex_none();
    return program.tint
      ? svg(program.icon).size(15).flex_none().text_color(t.foreground)
      : image(program.icon).size(15).flex_none();
  }

  row(t, a, on) {
    return v_flex().id(`inbox-${a.address}`).flex_none().px(10).py(8).gap(3).rounded(8).cursor_pointer()
      .when(on, (el) => el.bg(t.selected))
      .hover((s) => s.bg(on ? t.selected : t.hover))
      .on_click((e, cx) => this.pick(a.address, cx))
      .child(h_flex().gap(8).items_center()
        .child(this.status(t, a.status))
        .child(div().flex_1().min_w(0).truncate().font_semibold().text_color(t.foreground).child(clean(a.title) || a.tab_name))
        .child(div().flex_none().text_size(11).text_color(t.dim).child(age(a.since))))
      .child(div().pl(22).truncate().text_size(11.5)
        .text_color(a.status === "blocked" ? t.blocked : t.muted)
        .child(a.status === "blocked" ? `Needs you  ·  ${a.space_name}` : a.space_name));
  }

  render() {
    const t = theme();
    const list = this.list();
    const agent = this.current(list);
    const pane = agent && panes().find((p) => p.pane === agent.pane);
    const lines = agent && this.screen.address === agent.address ? this.screen.lines : [];
    const waiting = list.filter((a) => a.status === "blocked").length;
    const font = settings();

    const root = h_flex().id("agent-inbox").track_focus(this.handle).size_full().min_h(0).items_stretch()
      .bg(t.popover).text_size(13)
      .on_key_down((e, cx) => {
        if (e.key === "escape") return closeOverlay(props().overlay);
        if (e.key !== "down" && e.key !== "up") return;
        cx.stop_propagation();
        if (!list.length) return;
        const at = list.findIndex((a) => a.address === agent.address);
        const next = (at + (e.key === "down" ? 1 : list.length - 1)) % list.length;
        this.pick(list[next].address, cx);
      });

    const side = v_flex().w(290).flex_none().h_full().min_h(0).p(10).gap(8).bg(t.chrome)
      .child(h_flex().px(10).pt(6).pb(2).items_center()
        .child(div().flex_1().text_size(15).font_semibold().text_color(t.foreground).child("Agents"))
        .child(div().text_size(11.5).text_color(waiting ? t.blocked : t.dim)
          .child(waiting ? `${waiting} waiting on you` : `${list.length} running`)))
      .child(v_flex().id("inbox-list").flex_1().min_h(0).gap(2).overflow_y_scrollbar()
        .children(list.map((a) => this.row(t, a, a.address === agent?.address))));

    if (!agent) {
      return root.child(side).child(v_flex().flex_1().h_full().items_center().justify_center()
        .text_color(t.dim).child("No agents running. Ctrl+Shift+Enter starts Claude Code."));
    }

    return root.child(side).child(v_flex().flex_1().min_w(0).h_full().min_h(0)
      .child(h_flex().h(46).flex_none().px(16).gap(9).items_center().border_b(1).border_color(t.border)
        .child(this.icon(t, agent.program))
        .child(div().flex_1().min_w(0).truncate().text_color(t.muted)
          .child([pane?.cwd?.split("/").pop(), pane?.branch].filter(Boolean).join("  ·  ") || agent.space_name))
        .child(div().flex_none().text_size(11.5).text_color(t[agent.status] ?? t.dim).child(WORD[agent.status] ?? ""))
        .child(div().id("inbox-open").flex_none().px(9).py(4).rounded(6).text_size(12).cursor_pointer()
          .text_color(t.foreground).bg(t.raised).hover((s) => s.bg(t.selected))
          .on_click(() => this.open(agent)).child("Go to agent")))
      .child(v_flex().flex_1().min_h(0).overflow_hidden().justify_end().px(16).py(12).bg(t.background)
        .font_family(font.font_family ?? "JetBrains Mono").text_size(12).text_color(t.foreground)
        .children(lines.map((l) => RULE.test(l)
          ? div().h(1).my(7).flex_none().bg(t.border)
          : div().flex_none().min_h(17).child(l || " "))))
      .child(v_flex().flex_none().p(12).gap(6).border_t(1).border_color(t.border)
        .child(h_flex().h(38).px(12).items_center().rounded(8).border_1().border_color(t.input).bg(t.background)
          .child(Input.new(this.input).flex_1().h_full().text_size(13).text_color(t.foreground)))
        .child(div().px(2).text_size(11.5).text_color(this.note?.bad ? t.blocked : t.dim)
          .child(this.note?.text ?? "↑ ↓ choose    Enter send    Esc close"))));
  }
}
