package main

import (
	"fmt"
	"io"
	"log"
	"net/http"
	"strings"
)

func Delete() {
	req, err := http.NewRequest(http.MethodDelete, "http://localhost:8080/api/v1/tasks/5", nil)
	if err != nil {
		log.Fatal(err)
	}

	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		log.Fatal(err)
	}

	defer resp.Body.Close()

	b, err := io.ReadAll(resp.Body)
	if err != nil {
		log.Fatal(err)
	}

	fmt.Println(string(b), resp.StatusCode)
}

func Update() {
	req, err := http.NewRequest(http.MethodPatch, "http://localhost:8080/api/v1/tasks/2", strings.NewReader(`{"title":"Seguir aprendiendo sobre Inglés"}`))
	if err != nil {
		log.Fatal(err)
	}

	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		log.Fatal(err)
	}

	defer resp.Body.Close()

	b, err := io.ReadAll(resp.Body)
	if err != nil {
		log.Fatal(err)
	}

	fmt.Println(string(b), resp.StatusCode)
}

func main() {
	//Delete()

	Update()
}
