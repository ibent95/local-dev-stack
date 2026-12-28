package commands

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

type generatedFile struct {
	path    string
	content string
}

var goReserved = map[string]bool{
	"break": true, "case": true, "chan": true, "const": true, "continue": true,
	"default": true, "defer": true, "else": true, "fallthrough": true, "for": true,
	"func": true, "go": true, "goto": true, "if": true, "import": true,
	"interface": true, "map": true, "package": true, "range": true, "return": true,
	"select": true, "struct": true, "switch": true, "type": true, "var": true,
}

// Make generates a controller, service, repository, model, request, response,
// middleware, enum or a connected module under src/. Existing files are never
// overwritten.
func Make(args []string) error {
	if len(args) != 2 {
		return fmt.Errorf("usage: go run . make <controller|service|repository|model|request|response|middleware|enum|module> <name>")
	}
	kind := strings.ToLower(args[0])
	name, err := normalizeName(args[1])
	if err != nil {
		return err
	}
	var files []generatedFile
	switch kind {
	case "controller":
		files = append(files, controllerFile(name, false))
	case "service":
		files = append(files, standaloneServiceFile(name))
	case "repository":
		files = append(files, standaloneRepositoryFile(name))
	case "model":
		files = append(files, modelFile(name))
	case "request":
		files = append(files, requestFile(name))
	case "response":
		files = append(files, responseFile(name))
	case "middleware":
		files = append(files, middlewareFile(name))
	case "enum":
		files = append(files, enumFile(name))
	case "module":
		files = append(files,
			modelFile(name),
			requestFile(name),
			responseFile(name),
			moduleRepositoryFile(name),
			moduleServiceFile(name),
			controllerFile(name, true),
		)
	default:
		return fmt.Errorf("unknown generator %q", kind)
	}
	return writeGenerated(files)
}

func normalizeName(raw string) (string, error) {
	name := strings.ToLower(raw)
	name = strings.ReplaceAll(name, "-", "_")
	if name == "" || name[0] < 'a' || name[0] > 'z' {
		return "", fmt.Errorf("name must start with a lowercase letter")
	}
	for _, char := range name {
		allowed := (char >= 'a' && char <= 'z') || (char >= '0' && char <= '9') || char == '_'
		if !allowed {
			return "", fmt.Errorf("name must use lowercase letters, digits, '_' or '-'")
		}
	}
	if goReserved[name] {
		return "", fmt.Errorf("name %q is a Go keyword", name)
	}
	return name, nil
}

func exported(name string) string {
	return strings.ToUpper(name[:1]) + name[1:]
}

func writeGenerated(files []generatedFile) error {
	for _, file := range files {
		if _, err := os.Stat(file.path); err == nil {
			return fmt.Errorf("%s already exists; nothing was generated", file.path)
		}
	}
	for _, file := range files {
		if err := os.MkdirAll(filepath.Dir(file.path), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(file.path, []byte(file.content), 0o644); err != nil {
			return err
		}
	}
	return nil
}

func controllerFile(name string, module bool) generatedFile {
	title := exported(name)
	if module {
		return generatedFile{
			path: "src/controllers/" + name + ".go",
			content: fmt.Sprintf(`package controllers

import (
	"net/http"

	"app/src/responses"
	"app/src/services"
	"app/src/shared"
)

// %[2]s is a generated handler. Register GET /%[1]s/{id} in bootstrap/routes.go.
func %[2]s(w http.ResponseWriter, r *http.Request) {
	service := services.New%[2]s()
	item, err := service.Find(1)
	if err != nil {
		shared.Utility().Write(w, shared.Utility().Error("record not found", http.StatusNotFound))
		return
	}
	response := responses.%[2]s{ID: item.ID, Name: item.Name}
	shared.Utility().Write(w, shared.Utility().OK(response, "OK"))
}
`, name, title),
		}
	}
	return generatedFile{
		path: "src/controllers/" + name + ".go",
		content: fmt.Sprintf(`package controllers

import "net/http"

// %[2]s is a generated handler. Register it in bootstrap/routes.go.
func %[2]s(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	_, _ = w.Write([]byte("<h1>%[2]s</h1>"))
}
`, name, title),
	}
}

func standaloneServiceFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/services/" + name + ".go",
		content: fmt.Sprintf(`package services

// %[2]s holds the business rules for %[1]s.
type %[2]s struct{}

// New%[2]s builds the %[2]s service.
func New%[2]s() *%[2]s {
	return &%[2]s{}
}
`, name, title),
	}
}

func standaloneRepositoryFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/repositories/" + name + ".go",
		content: fmt.Sprintf(`package repositories

// %[2]s provides data access for %[1]s.
type %[2]s struct{}

// New%[2]s builds the %[2]s repository.
func New%[2]s() *%[2]s {
	return &%[2]s{}
}
`, name, title),
	}
}

func moduleRepositoryFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/repositories/" + name + ".go",
		content: fmt.Sprintf(`package repositories

import "app/src/models"

// %[2]s provides data access for %[1]s.
type %[2]s struct{}

// New%[2]s builds the %[2]s repository.
func New%[2]s() *%[2]s {
	return &%[2]s{}
}

// Find returns one example record. Replace this with a database query.
func (r *%[2]s) Find(id int64) (models.%[2]s, error) {
	return models.%[2]s{ID: id, Name: "Example"}, nil
}
`, name, title),
	}
}

func moduleServiceFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/services/" + name + ".go",
		content: fmt.Sprintf(`package services

import (
	"app/src/models"
	"app/src/repositories"
)

// %[2]s holds the business rules for %[1]s.
type %[2]s struct {
	repository *repositories.%[2]s
}

// New%[2]s builds the %[2]s service.
func New%[2]s() *%[2]s {
	return &%[2]s{repository: repositories.New%[2]s()}
}

// Find loads one record through the repository.
func (s *%[2]s) Find(id int64) (models.%[2]s, error) {
	return s.repository.Find(id)
}
`, name, title),
	}
}

func modelFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/models/" + name + ".go",
		content: fmt.Sprintf(`package models

// %[2]s is the data model for %[1]s. Add fields for your table.
type %[2]s struct {
	ID   int64  `+"`json:\"id\"`"+`
	Name string `+"`json:\"name\"`"+`
}
`, name, title),
	}
}

func requestFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/requests/" + name + ".go",
		content: fmt.Sprintf(`package requests

// %[2]sRequest holds accepted input fields for %[1]s.
type %[2]sRequest struct {
	Name string `+"`json:\"name\"`"+`
}
`, name, title),
	}
}

func responseFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/responses/" + name + ".go",
		content: fmt.Sprintf(`package responses

// %[2]s exposes only the approved output fields for %[1]s.
type %[2]s struct {
	ID   int64  `+"`json:\"id\"`"+`
	Name string `+"`json:\"name\"`"+`
}
`, name, title),
	}
}

func middlewareFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/middlewares/" + name + ".go",
		content: fmt.Sprintf(`package middlewares

import "net/http"

// %[2]s is a generated middleware for %[1]s. Wrap a handler with it in
// bootstrap/routes.go.
func %[2]s(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		next.ServeHTTP(w, r)
	})
}
`, name, title),
	}
}

func enumFile(name string) generatedFile {
	title := exported(name)
	return generatedFile{
		path: "src/enums/" + name + ".go",
		content: fmt.Sprintf(`package enums

// %[2]s values.
const (
	%[2]sPending = "pending"
	%[2]sActive  = "active"
)
`, name, title),
	}
}
