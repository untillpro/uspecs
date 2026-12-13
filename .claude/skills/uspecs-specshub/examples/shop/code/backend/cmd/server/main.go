// Command server serves the ordering API, the tab and the bill of a table, for the QR app, and the kitchen API, the
// tickets to prepare, for the kitchen display.
package main

import (
	"log"
	"net/http"

	"example.com/ordering-backend/kitchen"
	"example.com/ordering-backend/payments"
	"example.com/ordering-backend/pos"
	"example.com/ordering-backend/tabs"
)

func main() {
	client := pos.NewClient()
	tickets := kitchen.NewTickets()
	tabService := tabs.NewService(client, tickets)
	bills := payments.NewBills(client, payments.NewProvider())
	http.HandleFunc("POST /tables/{table}/orders", tabService.HandleOrder)
	http.HandleFunc("POST /tables/{table}/shares", bills.HandleShare)
	http.HandleFunc("GET /kitchen/tickets", tickets.HandleQueue)
	http.HandleFunc("POST /kitchen/tickets/{order}/ready", tickets.HandleReady)
	log.Fatal(http.ListenAndServe(":8080", nil))
}
