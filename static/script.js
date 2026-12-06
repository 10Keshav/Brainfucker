const form = document.querySelector("form");
console.log(form);

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  console.log("submitted");

  const response = await fetch("/interpret", {
    method: "POST",
    headers: {
      "Content-type": "application/x-www-form-urlencoded",
    },
    body: new URLSearchParams(new FormData(form)),
  });

  const result = await response.text();
  console.log(result);

  document.querySelector("#output").textContent = result;
});

const codeInput = document.querySelector("textarea[name='code']");

codeInput.addEventListener("keydown", (e) => {
  if (e.key == "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    form.requestSubmit();
  }
});
