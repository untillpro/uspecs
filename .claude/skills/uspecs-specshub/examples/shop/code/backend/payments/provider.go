package payments

// Provider charges a share through the payment provider, and takes the webhook of its result.
type Provider struct{}

func NewProvider() *Provider {
	return &Provider{}
}

// Charge asks the payment provider to charge a share; its result comes by a webhook.
func (p *Provider) Charge(share string) error {
	return nil
}

// HandleWebhook takes the result of a charge, and charges again when it was refused.
func (p *Provider) HandleWebhook(share string, refused bool) error {
	if refused {
		return p.Charge(share)
	}
	return nil
}
