// Package payments settles the bill of a table, its shares and its tips, through the payment provider.
package payments

import (
	"net/http"

	"example.com/ordering-backend/pos"
)

// Bills holds the outstanding amount of each table, and its shares.
type Bills struct {
	pos      *pos.Client
	provider *Provider
}

func NewBills(client *pos.Client, provider *Provider) *Bills {
	return &Bills{pos: client, provider: provider}
}

// HandleShare charges a share of the bill of a table, with its tip.
func (b *Bills) HandleShare(w http.ResponseWriter, r *http.Request) {
	if err := b.provider.Charge(r.PathValue("table")); err != nil {
		http.Error(w, err.Error(), http.StatusPaymentRequired)
		return
	}
	w.WriteHeader(http.StatusAccepted)
}
