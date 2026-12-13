// Queue polls the tickets to prepare from the Kitchen API of the ordering backend, oldest first.

export interface Ticket {
  order: string;
  table: string;
  placedAt: string;
  lines: string[];
}

export class Queue {
  private last: Ticket[] = [];
  stale = false;

  async refresh(): Promise<Ticket[]> {
    try {
      const response = await fetch("/kitchen/tickets");
      this.last = (await response.json()) as Ticket[];
      this.stale = false;
    } catch {
      this.stale = true;
    }
    return this.last;
  }

  async ready(order: string): Promise<void> {
    await fetch(`/kitchen/tickets/${order}/ready`, { method: "POST" });
  }
}
