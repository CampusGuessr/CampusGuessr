let currentRoundID = null;

async function startRound()  {
    const response = await fetch("/api/current_round");
    const data = await response.json();

    if(!response.ok){
        console.error("Konnte Runde nicht Laden");
        return;
    }

    document.getElementById("photo").src = data.image_path ;
}

async function startNextRound() {
    const response = await fetch("/api/next_round",{
        method: "POST"
    });

    if(!response.ok){
        console.error("Konnte Runde nicht Erhöhen");
        return;
    }

    await startRound();
}

async function submitGuess(lat, lng) {
    const response = await fetch("/api/submit_guess" ,{
        method: "POST",
        headers:{
            "Content-Type": "application/json",
        },

        body: JSON.stringify({
            guess_lat: lat,
            guess_lng: lng,
        }),
    });

    if(!response.ok){
        console.error("Fehler bei Auswertung");
        return;
    }

    const result = await response.json();//TODO
    return result;

}

