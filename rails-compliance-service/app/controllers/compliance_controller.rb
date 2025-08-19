
class ComplianceController < ApplicationController
  skip_before_action :verify_authenticity_token

  # /verify - POST { investor_pubkey: "..." }
  # Returns: { approved: true, signature: "...", message: "..." }
  def verify
    investor = params[:investor_pubkey]
    # In a real service, perform KYC/AML checks here and create a signed approval.
    # For demo, we return a placeholder message and no real crypto signature.
    message = "approved:#{investor}:asset:demo_asset:nonce:1:expiry:#{Time.now.to_i + 3600}"
    render json: { approved: true, message: message, signature: 'demo-signature' }
  end
end
