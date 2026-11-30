import { getMarkerLatLng, setResultMarker} from './map/markers.js'
import { fakeResult } from './fakeResult.js'
import { myMap, reset, map, swapPanels} from './main.js'
import { resetMap } from './map/map.js';


const guess = document.getElementById('guess');
const weiter = document.getElementById('weiter');
const score = document.getElementById('score');
const distanzDisplay = document.getElementById('distanzDisplay');
const pointsDisplay = document.getElementById('pointsDisplay');

export let roundOver = false;

guess.addEventListener('click' , () => {
    if (getMarkerLatLng() !== null) {
        roundOver = true;
        setResultMarker(fakeResult, myMap);

        if(map.classList.contains('small')){
                swapPanels();
            }
        
        resetMap();

        weiter.hidden   = false;
        score.hidden    = false;
        guess.hidden    = true;
        
        distanzDisplay.textContent = fakeResult.distance_in_meter;
        pointsDisplay.textContent = fakeResult.points;

    }
})

weiter.addEventListener('click' , () => {
    if (getMarkerLatLng() !== null && roundOver){
        reset(myMap);
        roundOver = false;

        weiter.hidden    = true;
        guess.hidden     = false;
        score.hidden     = true;

        if(map.classList.contains('big')){
                swapPanels();
            }

    }

})