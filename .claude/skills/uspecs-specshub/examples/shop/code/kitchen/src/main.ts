// The kitchen screen: draws the queue of the tickets, and marks a ticket ready on a touch.

import { Queue } from "./queue.js";

const queue = new Queue();

async function draw(): Promise<void> {
  const tickets = await queue.refresh();
  const list = document.getElementById("queue")!;
  list.classList.toggle("stale", queue.stale);
  list.replaceChildren(
    ...tickets.map((ticket) => {
      const item = document.createElement("li");
      item.textContent = `${ticket.table}: ${ticket.lines.join(", ")}`;
      item.onclick = () => void queue.ready(ticket.order).then(draw);
      return item;
    }),
  );
}

setInterval(() => void draw(), 5000);
void draw();
