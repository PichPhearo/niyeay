// Moves the mouse of a Mac for `try_mac.sh`: `click x y` or `drag x y x2 y2`.
ObjC.import("CoreGraphics");

const [MOVED, DOWN, UP, DRAGGED] = [5, 1, 2, 6];

function run([action, ...places]) {
  const [x, y, toX, toY] = places.map(Number);
  const send = (type, x, y) => {
    $.CGEventPost(0, $.CGEventCreateMouseEvent(null, type, { x, y }, 0));
    delay(0.05);
  };
  send(MOVED, x - 3, y - 3);
  send(MOVED, x, y);
  delay(0.3);
  send(DOWN, x, y);
  if (action === "drag") {
    for (let step = 1; step <= 20; step++) {
      send(DRAGGED, x + ((toX - x) * step) / 20, y + ((toY - y) * step) / 20);
    }
    delay(0.2);
    send(UP, toX, toY);
  } else {
    send(UP, x, y);
  }
}
