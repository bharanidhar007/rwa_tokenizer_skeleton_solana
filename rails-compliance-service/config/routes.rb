
Rails.application.routes.draw do
  post '/verify', to: 'compliance#verify'
end
