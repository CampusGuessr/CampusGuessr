export async function getCurrentRoundImaged()  {
    const response = await fetch("/api/get_current_round_image");
    const data = await response.json();

    if(!response.ok){
        console.error("Konnte Runde nicht Laden");
        return;
    }

    document.getElementById("photo").src = data.image_path ;
}

export async function startNextRound() {
    const response = await fetch("/api/next_round",{
        method: "POST"
    });

    if(!response.ok){
        console.error("Konnte Runde nicht Erhöhen");
        return;
    }

    await getCurrentRoundImaged();
}

export async function startRandomRound() {
    const response = await fetch("/api/random_round",{
        method: "POST"
    });

    if(!response.ok){
        console.error("Konnte Runde nicht Erhöhen");
        return;
    }

    await getCurrentRoundImaged();
}

export async function submitGuess(lat, lng) {
    const response = await fetch("/api/submit_guess" ,{
        method: "POST",
        headers:{
            "Content-Type": "application/json",
        },

        body: JSON.stringify({
            lat: lat,
            lng: lng,
        }),
    });

    if(!response.ok){
        console.error("Fehler bei Auswertung");
        return;
    }

    const result = await response.json();
    return result;

}