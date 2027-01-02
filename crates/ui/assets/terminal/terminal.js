import { FitAddon } from "./addon-fit.js";
import { Terminal } from "./xterm.js";

/**
 * Shows a terminal in `element` until that is removed. `rust` is Dioxus's channel to `terminal_connection.rs`: it gets
 * the size first and then what happens on the screen, and sends what to show.
 */
export async function show(element, rust) {
  // The page can be left while this file is still loading.
  if (!element.isConnected) return;

  const terminal = new Terminal({ scrollback: 1000 });
  const fit = new FitAddon();
  terminal.loadAddon(fit);
  terminal.open(element);
  leaveAnswersToHost(terminal.parser);
  skipWhatBreaksXterm(terminal);
  fit.fit();
  terminal.focus();

  const size = () => ({ columns: terminal.cols, rows: terminal.rows });
  const sendSize = () => rust.send({ resized: size() });
  rust.send(size());
  terminal.onData((data) => rust.send({ typed: data }));
  let correcting = false;
  terminal.onResize(() => {
    if (!correcting) sendSize();
  });
  // xterm.js misses that the window has got smaller before a full-screen program starts, and throws later.
  terminal.buffer.onBufferChange(({ type }) => {
    if (type !== "alternate") return;
    correcting = true;
    terminal.resize(terminal.cols, terminal.rows + 1);
    terminal.resize(terminal.cols, terminal.rows - 1);
    correcting = false;
  });
  // All browsers share the terminal's size, and one that reconnects can change it while another keeps the focus.
  terminal.textarea.addEventListener("focus", sendSize);
  terminal.onKey(sendSize);

  const write = async () => {
    for (;;) {
      const text = await rust.recv();
      terminal.write(text, () => rust.send({ drawn: text.length }));
    }
  };
  write();

  // Dioxus closes the channel when this function returns.
  await new Promise((resolve) => {
    const observer = new ResizeObserver(() => {
      if (element.isConnected) {
        fit.fit();
      } else {
        observer.disconnect();
        terminal.dispose();
        resolve();
      }
    });
    observer.observe(element);
  });
}

// With two open browsers, a program that asks for the cursor's position or the like would get two answers.
function leaveAnswersToHost(parser) {
  const questions = [
    { final: "c" },
    { prefix: ">", final: "c" },
    { final: "n" },
    { prefix: "?", final: "n" },
    { intermediates: "$", final: "p" },
    { prefix: "?", intermediates: "$", final: "p" },
  ];
  for (const question of questions) parser.registerCsiHandler(question, () => true);
  parser.registerDcsHandler({ intermediates: "$", final: "q" }, () => true);
  // A color is either asked for or set, and setting one is left to xterm.js.
  for (const color of [4, 10, 11, 12]) parser.registerOscHandler(color, (data) => data.includes("?"));
}

function skipWhatBreaksXterm(terminal) {
  // It throws for this erase in the last cell, and shows nothing more after that.
  for (const prefix of [undefined, "?"]) {
    terminal.parser.registerCsiHandler({ prefix, final: "J" }, ([mode]) => {
      const { cursorX, cursorY, length } = terminal.buffer.active;
      return mode === 1 && cursorX >= terminal.cols - 1 && cursorY === length - 1;
    });
  }
  // It does these as often as their count says, so a huge one blocks the tab for minutes.
  for (const final of "LMST") terminal.parser.registerCsiHandler({ final }, ([count]) => count > terminal.rows);
  for (const final of "IZb") terminal.parser.registerCsiHandler({ final }, ([count]) => count > terminal.cols);
  // It takes minutes for a long list of colors too. One that sets all 256 has about 6 kB.
  terminal.parser.registerOscHandler(4, ({ length }) => length > 16_384);
}
