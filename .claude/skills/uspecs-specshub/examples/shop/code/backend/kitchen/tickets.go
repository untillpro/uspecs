// Package kitchen keeps the orders placed at the tables as tickets for the kitchen, and which are ready.
package kitchen

import (
	"encoding/json"
	"net/http"
)

// Ticket is an order placed at a table, as the kitchen prepares it.
type Ticket struct {
	Order    string   `json:"order"`
	Table    string   `json:"table"`
	PlacedAt string   `json:"placedAt"`
	Lines    []string `json:"lines"`
}

// Tickets keeps the queue of the tickets to prepare, oldest first.
type Tickets struct {
	queue []Ticket
}

func NewTickets() *Tickets {
	return &Tickets{}
}

// Add puts the ticket of a placed order at the end of the queue.
func (t *Tickets) Add(ticket Ticket) {
	t.queue = append(t.queue, ticket)
}

// HandleQueue returns the tickets to prepare, oldest first.
func (t *Tickets) HandleQueue(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(t.queue)
}

// HandleReady takes a ticket off the queue.
func (t *Tickets) HandleReady(w http.ResponseWriter, r *http.Request) {
	order := r.PathValue("order")
	for i, ticket := range t.queue {
		if ticket.Order == order {
			t.queue = append(t.queue[:i], t.queue[i+1:]...)
			break
		}
	}
	w.WriteHeader(http.StatusNoContent)
}
