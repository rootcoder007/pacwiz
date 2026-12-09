package pacwiz_test

import (
	"fmt"
	"log"

	"github.com/rootcoder007/pacwiz/clients/go"
)

// Run R code in a lab. An R error comes back in the Result, not as a Go error.
func Example() {
	c, err := pacwiz.Start(false)
	if err != nil {
		log.Fatal(err)
	}
	defer c.Close()
	r, err := c.Run("fit <- lm(mpg ~ wt, data = mtcars)\nprint(round(coef(fit), 3))")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(r.Text)
	bad, _ := c.Run("stop('no')")
	fmt.Println(bad.IsError) // true
}

// Find, read and install packages, into the lab's own library.
func ExampleClient_Install() {
	c, err := pacwiz.Start(true)
	if err != nil {
		log.Fatal(err)
	}
	defer c.Close()
	found, _ := c.Find("negative binomial mixed model")
	fmt.Println(found.Text)
	if r, err := c.Install("glmmTMB"); err != nil || r.IsError {
		log.Fatal(err, r.Text)
	}
	v, _ := c.Run("packageVersion('glmmTMB')")
	fmt.Println(v.Text)
}

// Ask a model; "" lets pacwiz choose it.
func ExampleAye() {
	a, err := pacwiz.Aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?", "", false)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(a.Answer)
	fmt.Println(a.Model, a.Steps, a.Lab)
}
