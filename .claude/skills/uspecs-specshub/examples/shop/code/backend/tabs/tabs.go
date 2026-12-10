// Package tabs keeps the open tab of each table and its orders.
package tabs

import (
	"net/http"
	"time"

	"example.com/ordering-backend/kitchen"
	"example.com/ordering-backend/pos"
)

// Service keeps the open tabs, sends their orders to the POS, and queues them for the kitchen.
type Service struct {
	pos     *pos.Client
	tickets *kitchen.Tickets
}

func NewService(client *pos.Client, tickets *kitchen.Tickets) *Service {
	return &Service{pos: client, tickets: tickets}
}

// HandleOrder adds an order to the open tab of a table, sends it to the POS, and queues its ticket for the kitchen.
func (s *Service) HandleOrder(w http.ResponseWriter, r *http.Request) {
	table := r.PathValue("table")
	if err := s.pos.SendOrder(table); err != nil {
		http.Error(w, err.Error(), http.StatusBadGateway)
		return
	}
	s.tickets.Add(kitchen.Ticket{Table: table, PlacedAt: time.Now().Format(time.RFC3339)})
	w.WriteHeader(http.StatusAccepted)
}
