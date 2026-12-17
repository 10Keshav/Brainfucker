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
  console.log("Status:", response.status);
  console.log("OK:", response.ok);

  const result = await response.text();

  if (!response.ok) {
    document.querySelector("#output").textContent = "Error: " + result;
    return;
  }

  console.log(result);

  document.querySelector("#output").textContent = result;
});

const areas = document.querySelectorAll("textarea");

areas.forEach((textarea) => {
  textarea.addEventListener("keydown", (e) => {
    if (e.key == "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      form.requestSubmit();
    }
  });
});
form.requestSubmit();
