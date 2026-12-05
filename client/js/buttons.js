import { getMarkerLatLng, setResultMarker, singleMarker, realMarker} from './map/markers.js'
import { myMap, reset, map, swapPanels} from './main.js'
import { resetMap } from './map/map.js';
import {Polyline} from 'leaflet'
import { startNextRound, submitGuess } from "./api.js"

const guess = document.getElementById('guess');
const weiter = document.getElementById('weiter');
const score = document.getElementById('score');
const distanzDisplay = document.getElementById('distanzDisplay');
const pointsDisplay = document.getElementById('pointsDisplay');

export let roundOver = false;
let line;

guess.addEventListener('click' , async () => {
    const markerPos = getMarkerLatLng();
    if (markerPos !== null) {
        
        const result = await submitGuess(markerPos.lat, markerPos.lng);

        if(!result) return;

        roundOver = true;
        setResultMarker(result.get_location, myMap);

        if(map.classList.contains('small')){
                swapPanels();
            }
        
        resetMap();

        weiter.hidden   = false;
        score.hidden    = false;
        guess.hidden    = true;
        
        distanzDisplay.textContent = result.distance_in_meters;
        pointsDisplay.textContent = result.points;

        line = new Polyline ([singleMarker.getLatLng(), realMarker.getLatLng()], {
            color: '#2563eb',
            weight: 4,
        
        }).addTo(myMap)

    }
})

weiter.addEventListener('click' , () => {
    if (getMarkerLatLng() !== null && roundOver){
        startNextRound();
        reset(myMap);
        myMap.removeLayer(line);
        roundOver = false;

        weiter.hidden    = true;
        guess.hidden     = false;
        score.hidden     = true;

        if(map.classList.contains('big')){
                swapPanels();
            }

    }

})