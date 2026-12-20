// The browser checks start their own copy of the course from a temporary folder. start.py always
// serves on the same port, so if a course is already running there, the new server can't start and
// the check would quietly test, and write progress into, the running copy instead. Refuse to start.
const net = require("net");

function portInUse(port) {
  return new Promise((resolve) => {
    const socket = net.connect({ host: "127.0.0.1", port: Number(port) });
    socket.setTimeout(1000);
    socket.once("connect", () => {
      socket.destroy();
      resolve(true);
    });
    socket.once("timeout", () => {
      socket.destroy();
      resolve(false);
    });
    socket.once("error", () => resolve(false));
  });
}

async function refuseBusyPort(port) {
  if (await portInUse(port)) {
    console.error(
      `Port ${port} is already in use, probably by a course you have open. Stop it first ` +
        "(python3 start.py --stop), or this check would test that copy and change its progress.",
    );
    process.exit(2);
  }
}

module.exports = { refuseBusyPort };
