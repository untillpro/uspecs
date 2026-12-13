// Package pos sends the orders to the POS and reads the bill of a table from it.
package pos

// Client talks to the POS of the venue.
type Client struct{}

func NewClient() *Client {
	return &Client{}
}

// SendOrder sends the new lines of the tab of a table to the POS.
func (c *Client) SendOrder(table string) error {
	return nil
}

// MarkPaid tells the POS which lines of the bill of a table a share paid.
func (c *Client) MarkPaid(table string, lines []string) error {
	return nil
}
