import { FitAddon } from "./addon-fit.js";
import { Terminal } from "./xterm.js";

const RETRY_MS = 1000;
// xterm.js throws output away from 50 MB on, and needs seconds to show much less.
const MAX_WAITING = 1_000_000;

/** Shows the terminal at `url` in `element`, and reconnects until the terminal ends or the element is removed. */
export function open(element, url) {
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

  let socket;
  let start = "open";
  let waiting = 0;
  let behind = false;
  let missing = false;
  let lost = false;
  const send = (message) => {
    if (socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
  };
  const size = () => ({ columns: terminal.cols, rows: terminal.rows });

  const connect = () => {
    if (!element.isConnected) return;
    socket = new WebSocket(url);
    socket.onopen = () => {
      element.style.opacity = "";
      lost = false;
      send({ [start]: size() });
    };
    socket.onmessage = ({ data }) => {
      // A new shell would look like the one that has ended.
      start = "attach";
      behind ||= waiting > MAX_WAITING;
      // Every redraw starts with this, and has what was skipped before.
      if (data.startsWith("\x1bc")) missing = false;
      missing ||= behind;
      if (behind) return;
      waiting += data.length;
      terminal.write(data, () => {
        waiting -= data.length;
        if (behind && waiting === 0) {
          behind = false;
          send({ attach: size() });
        }
      });
    };
    socket.onclose = ({ code }) => {
      element.style.opacity = "0.5";
      if (code === 1000) {
        const skipped = missing ? ". Some of its last output was skipped." : "";
        terminal.write(`\r\n[This terminal has ended${skipped}]`);
      } else {
        // The redraw after the next connection removes it.
        if (!lost) terminal.write("\r\n[Not connected, trying again]");
        lost = true;
        setTimeout(reconnect, RETRY_MS);
      }
    };
  };
  const reconnect = async () => {
    if ((await isSignedOut()) && element.isConnected) {
      location.reload();
    } else {
      connect();
    }
  };
  connect();
  terminal.onData((data) => send({ write: data }));
  let correcting = false;
  terminal.onResize(() => {
    if (!correcting) send({ resize: size() });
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
  terminal.textarea.addEventListener("focus", () => send({ resize: size() }));
  terminal.onKey(() => send({ resize: size() }));

  // Also called when the page is left, which removes the element.
  const observer = new ResizeObserver(() => {
    if (element.isConnected) {
      fit.fit();
    } else {
      observer.disconnect();
      socket.close();
      terminal.dispose();
    }
  });
  observer.observe(element);
}

// A browser doesn't tell why the server refused a WebSocket.
async function isSignedOut() {
  try {
    const { status } = await fetch("/api/me");
    return status === 401;
  } catch {
    return false;
  }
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
