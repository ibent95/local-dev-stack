package shared

import (
	"encoding/json"
	"net/http"
)

// Envelope is the JSON body every API response uses. It mirrors the Laravel
// service boilerplate: data, message, status and an optional count.
type Envelope struct {
	Data    any    `json:"data,omitempty"`
	Message string `json:"message"`
	Status  int    `json:"status"`
	Count   *int   `json:"count,omitempty"`
}

// Response builds and writes API envelopes.
type Response struct{}

// New builds an envelope with an explicit status code.
func (Response) New(data any, message string, status int) Envelope {
	return Envelope{Data: data, Message: message, Status: status}
}

// OK builds a 200 envelope.
func (r Response) OK(data any, message string) Envelope {
	return r.New(data, message, http.StatusOK)
}

// Created builds a 201 envelope.
func (r Response) Created(data any, message string) Envelope {
	return r.New(data, message, http.StatusCreated)
}

// Error builds an envelope without data.
func (r Response) Error(message string, status int) Envelope {
	return r.New(nil, message, status)
}

// Write sends the envelope as JSON with its status code.
func (Response) Write(w http.ResponseWriter, envelope Envelope) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(envelope.Status)
	_ = json.NewEncoder(w).Encode(envelope)
}
